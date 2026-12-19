"""Lint one rule: code builds the questions, Jev answers them, code decides.

`plan` turns a parsed rule into one request (state plus questions) and the
facts code needs to read the answers. `decide` is the truth table: it compares
each answer with what the formula says and returns findings (confident) and
reviews (an answer between the thresholds).
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from fractions import Fraction

from . import questions as Q
from .parse import Constraint, Idx, Model, Mono, Objective, map_idx, offsets, render_term, set_treatment, window_lengths


@dataclass
class Plan:
    state: dict
    questions: dict
    terms: list[tuple[str, int]] = field(default_factory=list)  # (rendered term, sign)
    timings: list[tuple[int, str, int]] = field(default_factory=list)  # (term, index name, offset)
    sets: dict[str, str] = field(default_factory=dict)  # set name -> code's treatment
    absent: list[str] = field(default_factory=list)  # entity names not in the rule
    numbers: dict[str, Fraction] = field(default_factory=dict)  # option -> value
    windows: set[int] = field(default_factory=set)


@dataclass
class Finding:
    kind: str
    detail: str


# ---------------------------------------------------------------- numbers in text

WORDS = {w: i for i, w in enumerate(
    "zero one two three four five six seven eight nine ten eleven twelve".split())}
WORDS |= {"single": 1, "fifteen": 15, "twenty": 20, "thirty": 30, "dozen": 12}
NUMBER = re.compile(r"(?<![\w.])(\d+(?:\.\d+)?)(\s*%|\s*percent)?|\b(" + "|".join(WORDS) + r")\b", re.I)


def numbers_in(text: str) -> dict[str, Fraction]:
    """Each number in the description, keyed by the words around it."""
    out: dict[str, Fraction] = {}
    for m in NUMBER.finditer(text):
        if m.group(1):
            value = Fraction(m.group(1)) / (100 if m.group(2) else 1)
        else:
            value = Fraction(WORDS[m.group(3).lower()])
        before = text[: m.start()].split()[-3:]
        after = text[m.end():].split()[:2]
        key = " ".join(before + [m.group(0).strip()] + after).strip(" ,.;:")
        out.setdefault(key, value)
    return out


def generic(model: Model, name: str) -> str:
    ent = model.entities[name]
    text = ent.text
    for pos, s in enumerate(ent.index, start=1):
        text = text.replace("{" + str(pos) + "}", f"a given {model.sets[s].noun}")
    return text


def sign(m) -> int:
    return 1 if m.coef > 0 else -1


def term_questions(model: Model, p: Plan, terms: list[Mono], forall, where: str) -> None:
    """Render each term; ask whether it is described (its variable alone when it
    has one: a coefficient such as a big-M is rarely in the description)."""
    p.terms = [(render_term(model, m, forall), sign(m)) for m in terms]
    for k, m in enumerate(terms):
        core = Mono(m.coef, (), m.var, m.sums) if m.var else m
        names = [r.name for r in list(m.params) + ([m.var] if m.var else [])]
        p.questions[f"t{k}.mentioned"] = Q.mentioned(p.terms[k][0], names, where)
        if core is not m and m.params:
            p.questions[f"t{k}.mentioned_var"] = Q.mentioned(render_term(model, core, forall), [m.var.name], where)
        for name, off in offsets(m, forall).items():
            plain = map_idx(core, lambda i: Idx(name=i.name) if i.name == name else i)
            noun = model.sets[next(b.set for b in forall.bindings if b.name == name)].noun
            p.timings.append((k, name, off))
            p.questions[f"t{k}.timing.{name}"] = Q.timing(render_term(model, plain, forall), noun, off > 0)


# ------------------------------------------------------------------- planning


def plan(model: Model, c: Constraint | Objective) -> Plan:
    if isinstance(c, Objective):
        return plan_objective(model, c)
    p = Plan(Q.rule_state(model.purpose, c.rule.description), {"kind": Q.KIND})
    term_questions(model, p, c.terms, c.forall, "rule")
    for k, (text, _) in enumerate(p.terms):
        p.questions[f"t{k}.role"] = Q.equality_role(text) if c.op == "==" else Q.inequality_role(text)
    p.sets = set_treatment(model, c.forall, c.terms)
    for s in p.sets:
        decl = model.sets[s]
        p.questions[f"set.{s}.mentioned"] = Q.set_mentioned(decl.plural)
        p.questions[f"set.{s}.treatment"] = Q.set_treatment(decl.noun, decl.plural)
    present = {r.name for m in c.terms for r in ([m.var] if m.var else []) + list(m.params)}
    p.absent = [n for n in model.entities if n not in present]
    covered = [t for t, _ in p.terms]
    for n in p.absent:
        p.questions[f"absent.{n}"] = Q.involves(generic(model, n), covered)
    p.numbers = numbers_in(c.rule.description)
    p.windows = window_lengths(c)
    if p.numbers:
        options = {k: f"The number in '{k}'." for k in p.numbers}
        p.questions["number.given"] = Q.GIVES_NUMBER
        p.questions["number.which"] = Q.limit_number(options)
        p.questions["number.strict"] = Q.STRICTNESS
        p.questions["window.given"] = Q.HAS_WINDOW
        p.questions["window.which"] = Q.window_number(options)
    return p


def plan_objective(model: Model, o: Objective) -> Plan:
    p = Plan(Q.objective_state(model.purpose, o.rule.description), {"sense": Q.SENSE})
    term_questions(model, p, o.terms, None, "objective")
    for k, (text, _) in enumerate(p.terms):
        p.questions[f"t{k}.role"] = Q.objective_role(text)
    present = {r.name for m in o.terms for r in ([m.var] if m.var else []) + list(m.params)}
    p.absent = [n for n in model.entities if n not in present]
    for n in p.absent:
        p.questions[f"absent.{n}"] = Q.involves(generic(model, n), [t for t, _ in p.terms], "objective")
    return p


# ------------------------------------------------------------------- deciding


class Answers:
    def __init__(self, response):
        self.r = response.answers

    def noul(self, key: str) -> float:
        return self.r[key].noul

    def probs(self, key: str) -> dict[str, float]:
        return self.r[key].probabilities

    def top(self, key: str) -> tuple[str, float]:
        pr = self.probs(key)
        best = max(pr, key=pr.get)
        return best, pr[best]


def decide(model: Model, c: Constraint | Objective, p: Plan, a: Answers) -> tuple[list[Finding], list[str]]:
    found = [Finding("structure", x) for x in c.problems]
    review: list[str] = []
    objective = isinstance(c, Objective)
    where = "objective" if objective else "rule"

    if objective:
        want = "as_small_as_possible" if c.sense == "minimize" else "as_large_as_possible"
        other = next(k for k in Q.SENSE.criteria if k != want)
        if a.probs("sense")[other] > Q.PICK:
            found.append(Finding("objective_sense", f"formula says {c.sense}; the description aims for {other}"))

    else:
        exact = a.probs("kind")["exact_equality"]
        if c.op == "==" and 1 - exact > Q.PICK:
            found.append(Finding("equality_mismatch", "formula is an equality; the description sets a one-sided limit"))
        elif c.op != "==" and exact > Q.PICK:
            found.append(Finding("equality_mismatch", "formula is an inequality; the description requires equality"))

    # each term: is it described, and does its sign match its role?
    described = []
    for k, (text, s) in enumerate(p.terms):
        m = max(a.noul(f"t{k}.mentioned"), a.noul(f"t{k}.mentioned_var") if f"t{k}.mentioned_var" in a.r else 0)
        if m < Q.NO:
            found.append(Finding("term_not_described", text))
            continue
        if m < Q.YES:
            review.append(f"unclear whether the {where} includes: {text} ({m:.2f})")
        described.append((k, text, s))

    for k, name, off in p.timings:
        v = a.noul(f"t{k}.timing.{name}")
        when = "later" if off > 0 else "earlier"
        if v < Q.NO:
            found.append(Finding("timing", f"formula takes a {when} period ({name}{off:+d}) than described: {p.terms[k][0]}"))
        elif v < Q.YES:
            review.append(f"unclear whether the {when} period is described: {p.terms[k][0]} ({v:.2f})")

    if objective:
        for k, text, s in described:
            pr = a.probs(f"t{k}.role")
            # minimise: costs enter with +, gains with -. maximise: the reverse.
            cost_sign = 1 if c.sense == "minimize" else -1
            if s == cost_sign and pr["a_benefit_or_gain"] > Q.PICK:
                found.append(Finding("objective_term", f"a gain enters as a cost: {text}"))
            if s == -cost_sign and pr["a_cost_or_penalty"] > Q.PICK:
                found.append(Finding("objective_term", f"a cost enters as a gain: {text}"))
    elif c.op != "==":
        # normalised to  sum(terms) >= 0 : positive terms help, negative terms hinder
        for k, text, s in described:
            pr = a.probs(f"t{k}.role")
            if s > 0 and pr["makes_rule_harder_to_meet"] > Q.PICK:
                found.append(Finding("sign", f"should count against the rule but counts for it: {text}"))
            if s < 0 and pr["makes_rule_easier_to_meet"] > Q.PICK:
                found.append(Finding("sign", f"should count for the rule but counts against it: {text}"))
    elif len(described) >= 2:
        subject = max(described, key=lambda d: a.probs(f"t{d[0]}.role")["balanced_quantity"])
        if a.probs(f"t{subject[0]}.role")["balanced_quantity"] < 0.5:
            review.append("no term is clearly the quantity the balance defines")
        else:
            for k, text, s in described:
                if k == subject[0]:
                    continue
                pr = a.probs(f"t{k}.role")
                # in  sum(terms) == 0 , what adds to the subject has the opposite sign
                if pr["adds_to_it"] > Q.PICK and s == subject[2]:
                    found.append(Finding("sign", f"should add to '{subject[1]}' but is subtracted: {text}"))
                if pr["taken_from_it"] > Q.PICK and s != subject[2]:
                    found.append(Finding("sign", f"should be taken from '{subject[1]}' but is added: {text}"))

    for n in p.absent:
        v = a.noul(f"absent.{n}")
        if v > Q.YES:
            found.append(Finding("missing_term", f"description includes {generic(model, n)}"))
        elif v > Q.NO:
            review.append(f"unclear whether the {where} needs {generic(model, n)} ({v:.2f})")

    if objective:
        return found, review

    for s, treat in p.sets.items():
        if treat == "mixed" or a.noul(f"set.{s}.mentioned") < Q.NO:
            continue
        choice, prob = a.top(f"set.{s}.treatment")
        said = choice.split("_")[0]  # separately, added, only
        allowed = {"separate": {"separately"}, "total": {"added"}, "specific": {"only"}}[treat]
        if p.windows and treat == "separate" and model.sets[s].ordered:
            allowed = {"separately", "added"}  # a rolling window both repeats and adds up
        if prob > Q.PICK and said not in allowed:
            found.append(Finding("index", f"{model.sets[s].plural}: formula is {treat}, description says {choice}"))

    if p.numbers:
        check_number(c, p, a, found, review)
    return found, review


def check_number(c: Constraint, p: Plan, a: Answers, found: list[Finding], review: list[str]) -> None:
    if p.windows and a.noul("window.given") > Q.YES:
        key, prob = a.top("window.which")
        if prob > Q.PICK and p.numbers[key] not in p.windows:
            found.append(Finding("window", f"window of {sorted(p.windows)} periods; description says '{key}'"))
    if a.noul("number.given") < Q.YES:
        return
    key, prob = a.top("number.which")
    if prob < Q.PICK:
        review.append(f"unclear which number is the limit ({key}: {prob:.2f})")
        return
    n = p.numbers[key]
    if n in c.literals or (p.windows and n in p.windows):
        return  # the number is a coefficient or the window, not the bound
    var_signs = [1 if m.coef > 0 else -1 for m in c.terms if m.var is not None]
    if any(m.var is None for m in c.terms) and c.constant == 0:
        return  # the bound is a parameter
    if not var_signs:
        return
    at_least = sum(var_signs) >= 0  # orient so most variable terms are positive
    k = -c.constant if at_least else c.constant
    if c.op == ">" and c.integral:
        k = k + 1 if at_least else k - 1
    strict = a.probs("number.strict")["value_itself_excluded"]
    expect = {n}
    if c.integral and c.op != "==":
        shifted = n + 1 if at_least else n - 1
        if strict > Q.PICK:
            expect = {shifted}
        elif strict > 1 - Q.PICK:
            expect = {n, shifted}
    if k not in expect:
        kind = "off_by_one" if any(abs(k - e) == 1 for e in expect) else "bound"
        found.append(Finding(kind, f"formula's bound is {k}; description '{key}' gives {sorted(expect)}"))
