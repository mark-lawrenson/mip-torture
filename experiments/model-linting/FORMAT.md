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
