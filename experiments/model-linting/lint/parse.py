"""Parse, type-check, normalise and render the constraints of a model file.

Everything here is deterministic. Jev never sees the algebra: it sees the
English that `render_term` and `render_set` produce.
"""

from __future__ import annotations

import re
import tomllib
from dataclasses import dataclass, field
from fractions import Fraction
from pathlib import Path

# ---------------------------------------------------------------- model file


@dataclass
class SetDecl:
    name: str
    noun: str
    plural: str
    ordered: bool = False
    members: list[str] | None = None


@dataclass
class Entity:
    """A variable or a parameter: a name, index sets and an English template."""

    name: str
    kind: str  # "var" or "param"
    index: list[str]
    text: str
    integer: bool = False


@dataclass
class Rule:
    id: str
    description: str
    expr: str
    code: str = ""  # verbatim source, for rules from real models
    doc: str = ""  # where the description came from (real models)


@dataclass
class Model:
    name: str
    purpose: str
    sets: dict[str, SetDecl]
    entities: dict[str, Entity]
    objective: Rule
    constraints: list[Rule]
    raw: dict = field(repr=False, default_factory=dict)


def load(path: Path) -> Model:
    raw = tomllib.loads(path.read_text())
    sets = {
        k: SetDecl(k, v["noun"], v.get("plural", v["noun"] + "s"), v.get("ordered", False), v.get("members"))
        for k, v in raw["sets"].items()
    }
    entities: dict[str, Entity] = {}
    for kind, section in (("param", "params"), ("var", "vars")):
        for k, v in raw.get(section, {}).items():
            integer = v.get("integer", False) or v.get("type") in ("binary", "integer")
            entities[k] = Entity(k, kind, v.get("index", []), v["text"], integer)
    obj = raw["objective"]
    return Model(
        name=raw["name"],
        purpose=raw["purpose"],
        sets=sets,
        entities=entities,
        objective=Rule("objective", obj["description"], obj["expr"], obj.get("code", ""), obj.get("doc", "")),
        constraints=[
            Rule(c["id"], c["description"], c["expr"], c.get("code", ""), c.get("doc", ""))
            for c in raw.get("constraints", [])
        ],
        raw=raw,
    )


# ------------------------------------------------------------------- lexing

TOKEN = re.compile(
    r"\s*(?:(?P<num>\d+(?:\.\d+)?)|(?P<str>'[^']*')|(?P<id>[A-Za-z_][A-Za-z_0-9]*)"
    r"|(?P<op>\.\.|<=|>=|==|!=|[-+*/(){}\[\],:|<>=]))"
)


def tokens(text: str) -> list[tuple[str, str]]:
    out, pos = [], 0
    text = text.strip()
    while pos < len(text):
        m = TOKEN.match(text, pos)
        if not m or m.end() == pos:
            raise SyntaxError(f"cannot read {text[pos:pos + 20]!r}")
        pos = m.end()
        kind = m.lastgroup
        out.append((kind, m.group(kind)))
    out.append(("end", ""))
    return out


# ------------------------------------------------------------------ the tree


@dataclass(frozen=True)
class Idx:
    """An index expression: a bound name plus an offset, a literal, or card(S)."""

    name: str | None = None
    offset: int = 0
    literal: str | None = None
    card: str | None = None

    def __str__(self) -> str:
        if self.card:
            return f"card({self.card})"
        if self.literal is not None:
            return self.literal
        if self.offset:
            return f"{self.name}{self.offset:+d}"
        return self.name or "?"


@dataclass(frozen=True)
class Cond:
    left: Idx
    op: str
    right: Idx


@dataclass(frozen=True)
class Binding:
    name: str
    set: str | None  # None until a range binding is typed
    lo: Idx | None = None
    hi: Idx | None = None


@dataclass(frozen=True)
class Scope:
    bindings: tuple[Binding, ...]
    conds: tuple[Cond, ...] = ()


@dataclass(frozen=True)
class Ref:
    name: str
    idx: tuple[Idx, ...]

    def __str__(self) -> str:
        return self.name + (f"[{','.join(map(str, self.idx))}]" if self.idx else "")


@dataclass(frozen=True)
class Mono:
    """coef * params... * var, inside nested sums (outermost first)."""

    coef: Fraction
    params: tuple[Ref, ...] = ()
    var: Ref | None = None
    sums: tuple[Scope, ...] = ()

    def key(self):
        return (tuple(sorted(map(str, self.params))), str(self.var), self.sums)


class Parser:
    def __init__(self, text: str):
        self.t = tokens(text)
        self.i = 0

    def peek(self, k: int = 0) -> tuple[str, str]:
        return self.t[self.i + k]

    def take(self, value: str | None = None, kind: str | None = None) -> str:
        k, v = self.t[self.i]
        if (value is not None and v != value) or (kind is not None and k != kind):
            raise SyntaxError(f"expected {value or kind}, found {v or 'end'!r}")
        self.i += 1
        return v

    def at(self, value: str) -> bool:
        return self.t[self.i][1] == value

    # index expressions ---------------------------------------------------
    def idx(self) -> Idx:
        k, v = self.peek()
        if k == "num":
            self.take()
            return Idx(literal=v)
        if k == "str":
            self.take()
            return Idx(literal=v)
        if v == "card":
            self.take()
            self.take("(")
            s = self.take(kind="id")
            self.take(")")
            base = Idx(card=s)
        else:
            base = Idx(name=self.take(kind="id"))
        off = 0
        while self.at("+") or self.at("-"):
            # an offset only when a number follows; otherwise it ends the index
            if self.peek(1)[0] != "num":
                break
            sign = 1 if self.take() == "+" else -1
            off += sign * int(self.take(kind="num"))
        if off:
            if base.card:
                raise SyntaxError("offsets on card() are not supported")
            base = Idx(name=base.name, offset=off)
        return base

    def scope(self) -> Scope:
        self.take("{")
        binds, conds = [], []
        while True:
            name = self.take(kind="id")
            self.take("in")
            if self.peek()[0] == "id" and self.peek(1)[1] in (",", "}", "|") and self.peek()[1] != "card":
                binds.append(Binding(name, self.take()))
            else:
                lo = self.idx()
                self.take("..")
                hi = self.idx()
                binds.append(Binding(name, None, lo, hi))
            if self.at(","):
                self.take()
                continue
            break
        if self.at("|"):
            self.take()
            while True:
                left = self.idx()
                op = self.take()
                if op not in ("<", ">", "<=", ">=", "==", "!="):
                    raise SyntaxError(f"bad condition operator {op}")
                conds.append(Cond(left, op, self.idx()))
                if self.at("and"):
                    self.take()
                    continue
                break
        self.take("}")
        return Scope(tuple(binds), tuple(conds))

    # linear expressions -> list[Mono] -----------------------------------
    def expr(self) -> list[Mono]:
        out = self.product()
        while self.at("+") or self.at("-"):
            sign = 1 if self.take() == "+" else -1
            out = out + [scale(m, sign) for m in self.product()]
        return out

    def product(self) -> list[Mono]:
        out = self.unary()
        while self.at("*") or self.at("/"):
            if self.take() == "*":
                out = multiply(out, self.unary())
            else:
                d = Fraction(self.take(kind="num"))
                out = [scale(m, 1 / d) for m in out]
        return out

    def unary(self) -> list[Mono]:
        if self.at("-"):
            self.take()
            return [scale(m, -1) for m in self.unary()]
        k, v = self.peek()
        if k == "num":
            self.take()
            return [Mono(Fraction(v))]
        if v == "(":
            self.take()
            e = self.expr()
            self.take(")")
            return e
        if v == "sum":
            self.take()
            sc = self.scope()
            body = self.product()
            return [Mono(m.coef, m.params, m.var, (sc,) + m.sums) for m in body]
        name = self.take(kind="id")
        idx: tuple[Idx, ...] = ()
        if self.at("["):
            self.take()
            items = [self.idx()]
            while self.at(","):
                self.take()
                items.append(self.idx())
            self.take("]")
            idx = tuple(items)
        # whether it is a param or a var is settled when the model is known
        return [Mono(Fraction(1), (Ref(name, idx),))]


def scale(m: Mono, k) -> Mono:
    return Mono(m.coef * k, m.params, m.var, m.sums)


def multiply(a: list[Mono], b: list[Mono]) -> list[Mono]:
    out = []
    for x in a:
        for y in b:
            out.append(Mono(x.coef * y.coef, x.params + y.params, x.var or y.var, x.sums + y.sums))
            if x.var and y.var:
                raise SyntaxError("product of two variables is not linear")
    return out


# --------------------------------------------------------------- statements


@dataclass
class Constraint:
    rule: Rule
    forall: Scope | None
    op: str  # ">=", ">", "==" after normalisation
    terms: list[Mono]  # variable and parameter terms of  sum(terms) + constant  op  0
    constant: Fraction
    literals: set[Fraction]  # numeric coefficients written in the rule
    integral: bool  # whether every term is integer valued
    problems: list[str]  # deterministic findings


@dataclass
class Objective:
    rule: Rule
    sense: str  # "minimize" or "maximize"
    terms: list[Mono]
    problems: list[str]


def resolve(model: Model, monos: list[Mono]) -> list[Mono]:
    """Move the one variable reference of each monomial into `var`."""
    out = []
    for m in monos:
        vars_ = [p for p in m.params if p.name in model.entities and model.entities[p.name].kind == "var"]
        params = tuple(p for p in m.params if p not in vars_)
        if len(vars_) + (m.var is not None) > 1:
            raise SyntaxError("product of two variables is not linear")
        out.append(Mono(m.coef, params, vars_[0] if vars_ else m.var, m.sums))
    return out


def combine(monos: list[Mono]) -> tuple[list[Mono], Fraction]:
    """Merge identical terms and pull out the numeric constant."""
    acc: dict = {}
    order = []
    constant = Fraction(0)
    for m in monos:
        if m.var is None and not m.params and not m.sums:
            constant += m.coef
            continue
        k = m.key()
        if k not in acc:
            acc[k] = m
            order.append(k)
        else:
            acc[k] = Mono(acc[k].coef + m.coef, m.params, m.var, m.sums)
    return [acc[k] for k in order if acc[k].coef != 0], constant


def parse_constraint(model: Model, rule: Rule) -> Constraint:
    p = Parser(rule.expr)
    forall = None
    if p.at("forall"):
        p.take()
        forall = p.scope()
        p.take(":")
    left = p.expr()
    op = p.take()
    if op not in ("<=", ">=", "==", "<", ">", "="):
        raise SyntaxError(f"expected a comparison, found {op!r}")
    right = p.expr()
    p.take(kind="end")
    op = "==" if op == "=" else op
    # normalise to  E >= 0,  E > 0  or  E == 0
    if op in ("<=", "<"):
        monos = right + [scale(m, -1) for m in left]
        op = ">=" if op == "<=" else ">"
    else:
        monos = left + [scale(m, -1) for m in right]
    literals = {abs(m.coef) for m in left + right if m.params and m.coef not in (0, 1, -1)}
    monos = resolve(model, monos)
    terms, constant = combine(monos)
    terms = reanchor(model, forall, terms)
    problems = check(model, forall, terms)
    integral = all(m.coef.denominator == 1 for m in terms) and all(
        (m.var is None or model.entities.get(m.var.name, Entity("", "", [], "")).integer)
        and all(model.entities.get(q.name, Entity("", "", [], "")).integer for q in m.params)
        for m in terms
    ) and constant.denominator == 1
    return Constraint(rule, forall, op, terms, constant, literals, integral, problems)


def map_idx(m: Mono, f) -> Mono:
    ref = lambda r: Ref(r.name, tuple(f(i) for i in r.idx))  # noqa: E731
    scope = lambda sc: Scope(  # noqa: E731
        tuple(Binding(b.name, b.set, b.lo and f(b.lo), b.hi and f(b.hi)) for b in sc.bindings),
        tuple(Cond(f(c.left), c.op, f(c.right)) for c in sc.conds),
    )
    return Mono(m.coef, tuple(ref(r) for r in m.params), m.var and ref(m.var), tuple(scope(s) for s in m.sums))


def reanchor(model: Model, forall: Scope | None, terms: list[Mono]) -> list[Mono]:
    """Shift each ordered forall index so its most common offset is zero.

    `stock[t+1] == stock[t] + make[t+1]` then reads as `stock[t] == stock[t-1] + make[t]`.
    """
    if not forall:
        return terms
    for b in forall.bindings:
        if b.set not in model.sets or not model.sets[b.set].ordered:
            continue
        seen: list[int] = []
        for m in terms:
            map_idx(m, lambda i: (seen.append(i.offset) if i.name == b.name else None) or i)
        if not seen:
            continue
        best = max(set(seen), key=lambda k: (seen.count(k), -abs(k)))
        if best:
            terms = [
                map_idx(m, lambda i, s=best: Idx(name=i.name, offset=i.offset - s) if i.name == b.name else i)
                for m in terms
            ]
    return terms


def offsets(m: Mono, forall: Scope | None) -> dict[str, int]:
    """Offset of each forall index in the term's references (after reanchor)."""
    names = {b.name for b in forall.bindings} if forall else set()
    out: dict[str, int] = {}
    for r in ([m.var] if m.var else []) + list(m.params):
        for i in r.idx:
            if i.name in names and i.offset:
                out[i.name] = i.offset
    return out


def parse_objective(model: Model, rule: Rule) -> Objective:
    p = Parser(rule.expr)
    sense = p.take(kind="id")
    if sense not in ("minimize", "maximize"):
        raise SyntaxError("an objective starts with minimize or maximize")
    terms, _ = combine(resolve(model, p.expr()))
    p.take(kind="end")
    return Objective(rule, sense, terms, check(model, None, terms))


# ------------------------------------------------------ deterministic checks


def binding_set(model: Model, b: Binding, env: dict[str, str]) -> str | None:
    if b.set:
        return b.set
    for end in (b.lo, b.hi):
        if end and end.name in env:
            return env[end.name]
        if end and end.card:
            return end.card
    return None


def check(model: Model, forall: Scope | None, terms: list[Mono]) -> list[str]:
    """Index typing: every index is bound, of the declared set, and used."""
    problems: list[str] = []
    env: dict[str, str] = {}

    def bind(scope: Scope, where: str) -> None:
        for b in scope.bindings:
            s = binding_set(model, b, env)
            if s is None or s not in model.sets:
                problems.append(f"{where} index {b.name} ranges over an unknown set")
                continue
            if b.lo is not None and not model.sets[s].ordered:
                problems.append(f"{where} index {b.name} has a range over unordered set {s}")
            env[b.name] = s
        for c in scope.conds:
            for side in (c.left, c.right):
                idx_type(side, f"condition on {where}")

    def idx_type(i: Idx, where: str) -> str | None:
        if i.card:
            return i.card
        if i.literal is not None:
            return None
        if i.name not in env:
            problems.append(f"{where}: index {i.name} is not bound")
            return None
        if i.offset and not model.sets[env[i.name]].ordered:
            problems.append(f"{where}: offset on unordered set {env[i.name]}")
        return env[i.name]

    if forall:
        bind(forall, "forall")
    used: set[str] = set()
    for m in terms:
        saved = dict(env)
        for sc in m.sums:
            bind(sc, "sum")
        for ref in ([m.var] if m.var else []) + list(m.params):
            ent = model.entities.get(ref.name)
            if ent is None:
                problems.append(f"{ref.name} is not declared")
                continue
            if len(ref.idx) != len(ent.index):
                problems.append(f"{ref} has {len(ref.idx)} indices; {ent.name} takes {len(ent.index)}")
                continue
            for pos, (i, want) in enumerate(zip(ref.idx, ent.index)):
                if i.name:
                    used.add(i.name)
                got = idx_type(i, str(ref))
                if i.literal is not None:
                    members = model.sets[want].members
                    if i.literal.startswith("'") and (not members or i.literal.strip("'") not in members):
                        problems.append(f"{ref}: {i.literal} is not a member of {want}")
                elif got is not None and got != want:
                    problems.append(
                        f"{ref}: position {pos + 1} expects a {model.sets[want].noun} ({want}) "
                        f"but {i.name} is a {model.sets[got].noun} ({got})"
                    )
        for sc in m.sums:
            for c in sc.conds:
                for side in (c.left, c.right):
                    if side.name:
                        used.add(side.name)
            for b in sc.bindings:
                for end in (b.lo, b.hi):
                    if end and end.name:
                        used.add(end.name)
        env = saved
    if forall:
        for c in forall.conds:
            for side in (c.left, c.right):
                if side.name:
                    used.add(side.name)
        for b in forall.bindings:
            if b.name not in used:
                problems.append(f"forall index {b.name} is never used, so the rule repeats unchanged")
    return problems


# ---------------------------------------------------------------- rendering


def ordinal_shift(noun: str, plural: str, k: int) -> str:
    n = abs(k)
    unit = noun if n == 1 else plural
    word = "earlier" if k < 0 else "later"
    return f"{'one' if n == 1 else n} {unit} {word}"


def render_idx(model: Model, i: Idx, set_name: str, summed: set[str]) -> str:
    s = model.sets[set_name]
    if i.card:
        return f"the last {s.noun}"
    if i.literal is not None:
        lit = i.literal.strip("'")
        if s.ordered and lit == "1":
            return f"the first {s.noun}"
        return f"the {lit} {s.noun}" if i.literal.startswith("'") else f"{s.noun} {lit}"
    if i.name in summed:
        return f"each {s.noun} {i.name}"
    if i.offset:
        return f"{s.noun} {i.name}{i.offset:+d} ({ordinal_shift(s.noun, s.plural, i.offset)} than {s.noun} {i.name})"
    return f"{s.noun} {i.name}"


def render_ref(model: Model, ref: Ref, summed: set[str]) -> str:
    ent = model.entities[ref.name]
    text = ent.text
    for pos, (i, set_name) in enumerate(zip(ref.idx, ent.index), start=1):
        text = text.replace("{" + str(pos) + "}", render_idx(model, i, set_name, summed))
    return text


COND_WORDS = {"!=": "is not", "==": "is", "<": "comes before", "<=": "is at or before", ">": "comes after", ">=": "is at or after"}


def render_scope(model: Model, sc: Scope, env: dict[str, str]) -> str:
    parts = []
    for b in sc.bindings:
        s = model.sets[binding_set(model, b, env)]
        if b.lo is None:
            parts.append(f"all {s.plural}")
        else:
            lo = render_idx(model, b.lo, s.name, set()).replace(f"{s.noun} ", "", 1)
            hi = render_idx(model, b.hi, s.name, set()).replace(f"{s.noun} ", "", 1)
            parts.append(f"the {s.plural} from {s.noun} {lo} to {s.noun} {hi}")
        env[b.name] = s.name
    text = "added up over " + " and ".join(parts)
    for c in sc.conds:
        left = env.get(c.left.name)
        noun = model.sets[left].noun if left else ""
        rhs = render_idx(model, c.right, env.get(c.right.name, left), set()) if (c.right.name or c.right.literal) else str(c.right)
        text += f", where {noun} {c.left.name} {COND_WORDS[c.op]} {rhs}"
    return text


def render_term(model: Model, m: Mono, forall: Scope | None) -> str:
    env: dict[str, str] = {}
    if forall:
        for b in forall.bindings:
            env[b.name] = binding_set(model, b, env)
    summed = {b.name for sc in m.sums for b in sc.bindings}
    pieces = [render_ref(model, q, summed) for q in m.params]
    if m.var:
        pieces.append(render_ref(model, m.var, summed))
    text = " multiplied by ".join(pieces)
    for sc in m.sums:
        text += ", " + render_scope(model, sc, env)
    return text


def forall_sets(model: Model, forall: Scope | None) -> dict[str, str]:
    env: dict[str, str] = {}
    if forall:
        for b in forall.bindings:
            env[b.name] = binding_set(model, b, env)
    return env


def set_treatment(model: Model, forall: Scope | None, terms: list[Mono]) -> dict[str, str]:
    """For each set the rule touches: 'separate' (one rule per member), 'total' or 'specific'."""
    out: dict[str, str] = {}
    env = forall_sets(model, forall)
    for s in env.values():
        out[s] = "separate"
    for m in terms:
        local = dict(env)
        for sc in m.sums:
            for b in sc.bindings:
                s = binding_set(model, b, local)
                local[b.name] = s
                if b.lo is not None:
                    continue  # a window over a forall set stays 'separate'
                if out.get(s) == "separate":
                    out[s] = "mixed"
                elif s not in out:
                    out[s] = "total"
        for ref in ([m.var] if m.var else []) + list(m.params):
            ent = model.entities[ref.name]
            for i, s in zip(ref.idx, ent.index):
                if i.literal is not None or i.card:
                    out.setdefault(s, "specific")
    return out


def window_lengths(c: Constraint) -> set[int]:
    """Lengths of sums over a range  t+a .. t+b  of one bound index."""
    out = set()
    for m in c.terms:
        for sc in m.sums:
            for b in sc.bindings:
                if b.lo is not None and b.lo.name and b.lo.name == b.hi.name:
                    out.add(b.hi.offset - b.lo.offset + 1)
    return out


