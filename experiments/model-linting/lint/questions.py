"""Every question Jev is asked, and the thresholds code reads its answers with.

Jev never sees a formula. Code renders each term of a normalised rule in
English, and each question asks one thing about the rule's description.
"""

from __future__ import annotations

from typesafe_sdk import Choice, Noul, NoulCriteria

MODEL = "jev-preview"  # alias; each result records the version that answered (response.model)
YES = 0.7  # a Noul above this reads as yes
NO = 0.3  # below this as no; between them the question is not settled
PICK = 0.7  # a Choice's top option counts when its probability is above this


def rule_state(purpose: str, description: str) -> dict:
    return {"model_purpose": purpose, "rule": description}


def objective_state(purpose: str, description: str) -> dict:
    return {"model_purpose": purpose, "objective": description}


# ------------------------------------------------------------ rule questions

KIND = Choice(
    instructions="What does `rule` require?",
    criteria={
        "exact_equality": "Something must equal, be exactly, or balance against something else.",
        "one_sided_limit": "A minimum or a maximum: at least, at most, no more than, cannot exceed, or only if.",
    },
)


def mentioned(quantity: str, names: list[str], where: str = "rule") -> Noul:
    return Noul(
        instructions={
            "quantity": quantity,
            "names_in_the_model": names,
            "question": f"Does `{where}` refer to `quantity`?",
        }
    )


def timing(quantity: str, noun: str, later: bool) -> Noul:
    when = "a later" if later else "an earlier"
    return Noul(
        instructions={
            "quantity": quantity,
            "question": f"Does `rule` use `quantity` for {when} {noun} than the {noun} the rule is about?",
        }
    )


def inequality_role(quantity: str) -> Choice:
    return Choice(
        instructions={"quantity": quantity, "question": "Under `rule`, what does a larger value of `quantity` do?"},
        criteria={
            "makes_rule_easier_to_meet": "It counts toward a required minimum, or raises an allowed maximum such as a capacity, budget or permission.",
            "makes_rule_harder_to_meet": "It uses up an allowed maximum, or raises a required minimum such as a demand or requirement.",
        },
    )


def equality_role(quantity: str) -> Choice:
    return Choice(
        instructions={"quantity": quantity, "question": "In the balance that `rule` states, what role does `quantity` play?"},
        criteria={
            "balanced_quantity": "It is the quantity the rule defines or totals, such as a closing amount or a count.",
            "adds_to_it": "It adds to the quantity the rule defines.",
            "taken_from_it": "It is subtracted from the quantity the rule defines.",
        },
    )


def set_mentioned(plural: str) -> Noul:
    return Noul(instructions=f"Does `rule` say anything about {plural}?")


def set_treatment(noun: str, plural: str) -> Choice:
    return Choice(
        instructions=f"How does `rule` treat {plural}?",
        criteria={
            f"separately_for_each_{noun}": f"The requirement holds for each {noun} on its own.",
            f"added_up_over_{plural}": f"Amounts for different {plural} are added into one total.",
            f"only_particular_{plural}": f"The rule is about one particular {noun}, such as the first or last.",
        },
    )


def involves(quantity: str, covered: list[str], where: str = "rule") -> Noul:
    return Noul(
        instructions={
            "quantity": quantity,
            "already_covered": covered,
            "question": f"Does `{where}` mention `quantity` as something separate from everything in `already_covered`?",
        }
    )


GIVES_NUMBER = Noul(instructions="Does `rule` state its limit as a specific number?")


def limit_number(options: dict[str, str]) -> Choice:
    return Choice(instructions="Which number in `rule` is the value of its limit?", criteria=options)


STRICTNESS = Choice(
    instructions="Is the limit value in `rule` itself allowed?",
    criteria={
        "value_itself_allowed": "At least, at most, up to, no more than, no fewer than, or exactly: reaching the number is fine.",
        "value_itself_excluded": "More than, fewer than, less than, under or over: the number itself is not allowed.",
    },
)

HAS_WINDOW = Noul(instructions="Does `rule` apply to every run of a fixed number of consecutive periods?")


def window_number(options: dict[str, str]) -> Choice:
    return Choice(instructions="Which number in `rule` is the number of consecutive periods in each run?", criteria=options)


# ------------------------------------------------------- objective questions

SENSE = Choice(
    instructions="What does `objective` aim for?",
    criteria={
        "as_small_as_possible": "Make the total as small as possible, such as cost, time, distance or waste.",
        "as_large_as_possible": "Make the total as large as possible, such as profit, value or coverage.",
    },
)


def objective_role(quantity: str) -> Choice:
    return Choice(
        instructions={"quantity": quantity, "question": "How does `objective` treat `quantity`?"},
        criteria={
            "a_cost_or_penalty": "It is a cost, penalty, loss or delay: the objective wants less of it.",
            "a_benefit_or_gain": "It is revenue, value, profit or gain: the objective wants more of it.",
        },
    )


# -------------------------------------------------------------- one-question baseline


def from_code(code: str, where: str = "rule") -> Noul:
    """The single question for real models: verbatim code against verbatim documentation."""
    return Noul(
        instructions={
            "code": code,
            "question": f"Does `code` correctly implement `{where}` using the definitions in `declarations`?",
        },
    )


def baseline(formula: str) -> Noul:
    return Noul(
        instructions={"formula": formula, "question": "Does `formula` correctly implement `rule` using the definitions in `glossary`?"},
    )
