# Model file format

A model file is TOML. It holds the glossary of a MIP formulation, its objective
and constraints, each with the plain-English business description the modeller
wrote, and benchmark cases that replace one rule with a variant.

```toml
name = "lot_sizing"
purpose = "One sentence on what the model plans or decides."

[sets.T]
noun = "week"          # singular noun; plural defaults to noun + "s"
plural = "weeks"       # optional
ordered = true         # members are 1..card(T); needed for t-1, ranges and t > 1
members = ["day", "night"]   # optional, for named members written as 'night'

[params.demand]
index = ["P", "T"]
text = "the units of {1} ordered for delivery in {2}"
integer = true         # optional: the parameter only takes integer values

[vars.make]
index = ["P", "M", "T"]
type = "continuous"    # continuous, integer or binary
text = "the units of {1} made on {2} in {3}"

[objective]
description = "Minimise the total cost: ..."
expr = "minimize sum{p in P, t in T} cost[p]*make[p,t]"

[[constraints]]
id = "capacity"
description = "On each machine in each week, production hours cannot exceed availability."
expr = "forall{m in M, t in T}: sum{p in P} hours[p,m]*make[p,m,t] <= avail[m,t]"

[[cases]]
target = "capacity"    # a constraint id or "objective"
label = "bug"          # "bug" or "valid"
bug = "missing_term"   # for bugs: see the list below
expr = "..."           # the replacement formula; the description stays the same
note = "what is wrong, or why this variant is still right"
```

In `text`, `{k}` stands for the k-th index and is replaced by a noun phrase
such as "product p", "each product p", "week t-1 (one week earlier than week
t)" or "the night shift". Do not repeat the noun around it: write "the units of
{1}", not "the units of product {1}". A text should read as a noun phrase:
"the units of ...", "whether ...", "the cost of ...".

## Expressions

- `forall{i in I, j in J | i != j}: lhs OP rhs` with `OP` one of `<=`, `>=`,
  `==`, `<`, `>`. The `forall` part is optional.
- `sum{i in I, t2 in t..t+2 | t2 <= card(T)} body` sums the product that follows
  it; use parentheses to sum more than one term.
- Conditions after `|` compare indices: `<`, `<=`, `>`, `>=`, `==`, `!=`,
  joined with `and`.
- Index expressions: a bound name, a name plus or minus an integer (`t-1`), an
  integer literal (`1`), a quoted member (`'night'`), or `card(T)` (the last
  member of an ordered set).
- Terms are products of numbers, parameters and at most one variable: `3`,
  `0.2*total[d]`, `hours[p,m]*make[p,m,t]`, `bigM*(1 - y[j])`. Division only by
  a number. Scalar parameters have `index = []` and are written without brackets.

## Bug kinds

`sign_flip` (a term or the whole inequality points the wrong way),
`wrong_bound` (the limit is the wrong value or the wrong parameter),
`off_by_one` (strict against non-strict, a count or window one too long or short),
`missing_term` (a variable or parameter the description needs is left out),
`extra_term` (a term the description does not mention),
`missing_index` (a rule per member is pooled, or the wrong index is summed),
`wrong_index` (an index swapped, shifted or taken from the wrong set),
`objective_sense` (minimise against maximise),
`objective_term` (an objective term with the wrong sign or wrong role),
`equality_mismatch` (`==` where the description allows a range, or the reverse).

Check a file with `uv run --locked python -m lint.bench bench/<dir>/*.toml`
from `experiments/model-linting`. Every item must parse.

## Real models

Files under `bench/real/` hold rules taken from open-source models. They use the
format above, with these additions, and no `[[cases]]` until bugs are injected.

```toml
name = "pulp_computer_plant"
purpose = "One plain sentence written by the transcriber."

[source]
repo = "coin-or/pulp"
commit = "15ceb811e9e013033c61240967fd408faae5c7f9"
path = "examples/ComputerPlantProblem.py"
license = "MIT"
header = """The file's own opening comment, docstring or tutorial intro, verbatim, up to ~800 characters."""
declarations = """Verbatim code that declares the sets, data and variables, with their own comments.
Shorten long data tables to their first rows and write  ...  where you cut."""

[objective]
description = "verbatim documentation of the objective"
doc = "comment"     # comment | docstring | name | prose | math | none
code = """verbatim code of the objective"""
lines = "60-65"
expr = "minimize ..."   # transcription in the grammar above; "" if it cannot be expressed

[[constraints]]
id = "supply"
description = "The Supply maximum constraints are added for each supply node (plant)"
doc = "comment"
code = """for i in Plants:
    prob += (...)"""
lines = "67-72"
expr = "forall{p in P}: ..."
```

- `description` is the documentation exactly as the developer wrote it, with
  comment markers removed and lines joined. Never improve, complete or fix it.
- `doc` says where it came from: an adjacent `comment`, a `docstring`, only the
  constraint's `name` string, `prose` from a tutorial's text, a `math` line of a
  tutorial's formulation, or `none`. When there is none, `description = ""`.
- `code` is the verbatim source of the rule, including its loop.
- The glossary `text` of sets, params and vars is the transcriber's own wording,
  based only on names, comments and how the code uses them.
- `expr = ""` when the rule cannot be written in the grammar; it is still
  linted from its code.

Cases in real files add `code` beside `expr`: the bug written in the source
language, changed exactly as the transcribed `expr` is changed.
