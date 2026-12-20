"""Black-box objectives with a state Jev can read.

Each domain has a true objective (higher is better), a state for one candidate,
a holistic Score question, decomposed questions combined in code, a pairwise
question, a numeric encoding for the numeric surrogate and single-attribute
edits for monotonicity checks. The true utilities were written from the briefs
before any Jev call and were not tuned afterwards.
"""

import json
import math
import random
from pathlib import Path

import numpy as np

HERE = Path(__file__).parent

# ---------------------------------------------------------------- offsite plans

OFFSITE = {
    "venue": {"city_hotel": "a business hotel in the city centre", "countryside_lodge": "a countryside lodge",
              "beach_resort": "a beach resort abroad", "coworking_loft": "a rented coworking loft",
              "castle": "a historic castle"},
    "season": {"winter": "winter", "spring": "spring", "summer": "summer", "autumn": "autumn"},
    "duration": {"one_day": "one day, no overnight stay", "two_days": "two days, one night away",
                 "three_days": "three days, two nights away", "one_week": "one week away"},
    "catering": {"vegan_buffet": "a vegan buffet", "bbq": "a meat barbecue", "fine_dining": "a multi-course fine-dining dinner",
                 "food_trucks": "a choice of street-food trucks", "packed_lunches": "packed sandwich lunches"},
    "activity": {"hiking": "a mountain hike", "escape_room": "an escape room", "wine_tasting": "a wine tasting",
                 "hackathon": "a product hackathon", "spa": "a day at a luxury spa", "paintball": "paintball in the woods",
                 "cooking_class": "a group cooking class"},
    "travel": {"drive_30min": "a 30-minute drive from London", "coach_1h": "a one-hour coach ride from London",
               "train_2h": "a two-hour train ride from London", "flight_5h": "a five-hour flight from London"},
    "lodging": {"none": "no accommodation booked", "private_rooms": "a private room each",
                "shared_dorms": "shared dormitory rooms", "camping": "tents on a campsite"},
}

FAMILY_BRIEF = (
    "We are planning an offsite for 40 software engineers. Many of them have young children and need to be "
    "home most evenings. Two team members use wheelchairs. Several are vegetarian. The budget is tight. After "
    "a year of remote work the goal is to reconnect in a relaxed, low-pressure way, and the team asked that the "
    "event not centre on alcohol. Everyone is based in London.")
FAMILY_NEEDS = [
    "Can both wheelchair users take part fully in `plan`?",
    "Does `plan` fit a tight budget?",
    "Does `plan` let parents of young children be home most evenings?",
    "Does `plan` cater well for vegetarians?",
    "Does `plan` avoid centring the event on alcohol?",
    "Is `plan` an easy trip from London?",
    "Does `plan` give the team a relaxed, low-pressure way to reconnect?",
]
# Each value traces to a sentence of the brief; attributes the brief is silent on score 0.
FAMILY_UTILITY = {
    "venue": {"city_hotel": 1, "countryside_lodge": 1, "beach_resort": -2, "coworking_loft": 0, "castle": -1},
    "season": {"winter": 0, "spring": 0, "summer": 0, "autumn": 0},
    "duration": {"one_day": 2, "two_days": 0, "three_days": -2, "one_week": -4},
    "catering": {"vegan_buffet": 2, "bbq": -1, "fine_dining": -2, "food_trucks": 1, "packed_lunches": 1},
    "activity": {"hiking": -2, "escape_room": 1, "wine_tasting": -3, "hackathon": -2, "spa": -1, "paintball": -2,
                 "cooking_class": 1},
    "travel": {"drive_30min": 2, "coach_1h": 1, "train_2h": 0, "flight_5h": -3},
    "lodging": {"none": 1, "private_rooms": -1, "shared_dorms": -1, "camping": -3},
}

SALES_BRIEF = (
    "We are planning a celebration trip for 40 salespeople after a record year. Money is no object and the "
    "team expects luxury. They are adventurous, love good food and wine, and want to get away somewhere sunny. "
    "The trip is a reward, so it should feel like a holiday, not work.")
SALES_NEEDS = [
    "Does `plan` feel luxurious?",
    "Does `plan` offer the team some adventure?",
    "Does `plan` offer excellent food and wine?",
    "Does `plan` take the team somewhere sunny?",
    "Does `plan` feel like a holiday rather than work?",
]
SALES_UTILITY = {
    "venue": {"city_hotel": 0, "countryside_lodge": 0, "beach_resort": 3, "coworking_loft": -3, "castle": 2},
    "season": {"winter": -1, "spring": 1, "summer": 2, "autumn": 0},
    "duration": {"one_day": -2, "two_days": 0, "three_days": 2, "one_week": 2},
    "catering": {"vegan_buffet": -1, "bbq": 1, "fine_dining": 3, "food_trucks": 0, "packed_lunches": -2},
    "activity": {"hiking": 1, "escape_room": 0, "wine_tasting": 3, "hackathon": -3, "spa": 2, "paintball": 2,
                 "cooking_class": 1},
    "travel": {"drive_30min": -1, "coach_1h": -1, "train_2h": 0, "flight_5h": 1},
    "lodging": {"none": -1, "private_rooms": 2, "shared_dorms": -2, "camping": -1},
}


class Offsite:
    attributes = list(OFFSITE)

    def __init__(self, name, brief, needs, utility):
        self.name, self.brief, self.needs, self.utility = name, brief, needs, utility

    def sample(self, rng):
        return {k: rng.choice(list(v)) for k, v in OFFSITE.items()}

    def true(self, c):
        u = sum(self.utility[k][c[k]] for k in OFFSITE)
        # Common-sense infeasibilities, the same for both briefs.
        if c["lodging"] == "none" and c["duration"] != "one_day":
            u -= 4  # nowhere to sleep
        if c["duration"] == "one_day" and c["travel"] == "flight_5h":
            u -= 4  # ten hours of flying in one day
        return float(u)

    def describe(self, c, order=None):
        return {k: OFFSITE[k][c[k]] for k in (order or OFFSITE)}

    def state(self, c, variant=False):
        order = list(reversed(OFFSITE)) if variant else None
        return {"brief": self.brief, "plan": self.describe(c, order)}

    holistic_q = "How well does `plan` meet the needs described in `brief`?"
    holistic_levels = [
        "The plan conflicts with several needs in the brief.",
        "The plan conflicts with one important need in the brief.",
        "The plan is acceptable but has noticeable drawbacks for this group.",
        "The plan fits the brief well, with a minor drawback.",
        "The plan fits every need in the brief.",
    ]

    def questions(self, c=None, subject="plan"):
        qs = {"holistic": {"type": "score", "instructions": self.holistic_q.replace("`plan`", f"`{subject}`"),
                           "criteria": self.holistic_levels}}
        for i, need in enumerate(self.needs):
            qs[f"need_{i}"] = {"type": "noul", "instructions": need.replace("`plan`", f"`{subject}`")}
        return qs

    def decomposed(self, answers, prefix=""):
        return float(np.mean([answers[f"{prefix}need_{i}"]["noul"] for i in range(len(self.needs))]))

    def pair_state(self, a, b):
        return {"brief": self.brief, "plan_a": self.describe(a), "plan_b": self.describe(b)}

    pair_q = ("Does `plan_a` meet the needs described in `brief` better than `plan_b` does?",
              "Does `plan_b` meet the needs described in `brief` better than `plan_a` does?")

    def features(self, c):
        return [1.0 if c[k] == v else 0.0 for k in OFFSITE for v in OFFSITE[k]]

    def edits(self, c):
        for k, values in OFFSITE.items():
            for v in values:
                if v != c[k]:
                    yield {**c, k: v}

    def key(self, c):
        return json.dumps(c, sort_keys=True)


# ---------------------------------------------------------------- bread recipe, numbers with priors

BREAD = [  # name, low, high, step, peak, tolerance
    ("water_percent_of_flour", 55, 90, 1, 72, 8.0),
    ("salt_percent_of_flour", 0.0, 4.0, 0.1, 2.0, 0.7),
    ("bulk_proof_hours", 0.5, 12.0, 0.5, 4.0, None),  # log-scale tolerance
    ("oven_celsius", 160, 280, 5, 240, 25.0),
    ("bake_minutes", 15, 70, 1, None, 8.0),           # peak depends on oven temperature
]


def bread_z(x):
    water, salt, proof, oven, bake = x
    bake_peak = 40 - 0.25 * (oven - 240)
    return [(water - 72) / 8.0, (salt - 2.0) / 0.7, math.log(proof / 4.0) / 0.6, (oven - 240) / 25.0,
            (bake - bake_peak) / 8.0]


def _round(v, step):
    return round(round(v / step) * step, 1) if step < 1 else int(round(v / step) * step)


class Bread:
    name = "bread"
    attributes = [b[0] for b in BREAD]
    brief = ("A crusty country sourdough loaf made from white bread flour, baked on a stone. An expert panel "
             "judges crust, crumb and flavour.")
    needs = [
        "Is the amount of water in `recipe` about right for this loaf?",
        "Is the amount of salt in `recipe` about right for this loaf?",
        "Is the bulk proof time in `recipe` about right for this loaf?",
        "Is the oven temperature in `recipe` about right for this loaf?",
        "Does the bake time in `recipe` suit its oven temperature?",
    ]

    def sample(self, rng):
        return {n: _round(rng.uniform(lo, hi), step) for n, lo, hi, step, *_ in BREAD}

    def true(self, c):
        return -float(sum(z * z for z in bread_z([c[n] for n, *_ in BREAD])))

    def state(self, c, variant=False):
        names = [n for n, *_ in BREAD]
        order = list(reversed(names)) if variant else names
        return {"brief": self.brief, "recipe": {n: c[n] for n in order}}

    holistic_q = "How good would the loaf made from `recipe` be, judged as the loaf in `brief`?"
    holistic_levels = [
        "A failure: burnt, raw, flat or inedible.",
        "Clearly flawed: a major problem with crust, crumb or taste.",
        "Acceptable but unremarkable.",
        "Good, with a minor flaw.",
        "Excellent, bakery quality.",
    ]

    def questions(self, c=None, subject="recipe"):
        qs = {"holistic": {"type": "score", "instructions": self.holistic_q.replace("`recipe`", f"`{subject}`"),
                           "criteria": self.holistic_levels}}
        for i, need in enumerate(self.needs):
            qs[f"need_{i}"] = {"type": "noul", "instructions": need.replace("`recipe`", f"`{subject}`")}
        return qs

    def decomposed(self, answers, prefix=""):
        return float(np.mean([answers[f"{prefix}need_{i}"]["noul"] for i in range(len(self.needs))]))

    def pair_state(self, a, b):
        return {"brief": self.brief, "recipe_a": a, "recipe_b": b}

    pair_q = ("Would the loaf from `recipe_a` be better than the loaf from `recipe_b`, judged as the loaf in `brief`?",
              "Would the loaf from `recipe_b` be better than the loaf from `recipe_a`, judged as the loaf in `brief`?")

    def features(self, c):
        return [float(c[n]) for n, *_ in BREAD]

    def edits(self, c):
        for n, lo, hi, step, *_ in BREAD:
            span = (hi - lo) / 6
            for d in (-span, span):
                v = _round(min(hi, max(lo, c[n] + d)), step)
                if v != c[n]:
                    yield {**c, n: v}

    def key(self, c):
        return json.dumps(c, sort_keys=True)


class Abstract(Bread):
    """The bread landscape with its meaning removed: x1..x5 in [0, 1] and targets stated in the brief."""

    name = "abstract"
    attributes = ["x1", "x2", "x3", "x4", "x5"]
    brief = ("The objective is highest when each setting is close to its target and falls the further any setting "
             "is from its target. Targets: x1 0.49, x2 0.50, x3 0.30, x4 0.67, x5 0.45. "
             "Each setting has its own tolerance: x1 0.23, x2 0.18, x3 0.12, x4 0.21, x5 0.15.")
    targets = [0.49, 0.50, 0.30, 0.67, 0.45]
    tolerances = [0.23, 0.18, 0.12, 0.21, 0.15]
    needs = [f"Is `point.x{i}` within its tolerance of its target in `brief`?" for i in range(1, 6)]

    def true(self, c):  # exactly what the brief states
        x = list(self._x(c).values())
        return -float(sum(((v - t) / s) ** 2 for v, t, s in zip(x, self.targets, self.tolerances)))

    def _x(self, c):  # abstract coordinates of a bread recipe
        return {f"x{i + 1}": round((c[n] - lo) / (hi - lo), 2) for i, (n, lo, hi, *_) in enumerate(BREAD)}

    def state(self, c, variant=False):
        x = self._x(c)
        return {"brief": self.brief, "point": dict(reversed(x.items())) if variant else x}

    holistic_q = "How close is `point` to the targets in `brief`?"
    holistic_levels = [
        "Several settings are far outside their tolerance.",
        "One setting is far outside its tolerance.",
        "Some settings are a little outside their tolerance.",
        "Every setting is within its tolerance, some near the edge.",
        "Every setting is very close to its target.",
    ]

    def questions(self, c=None, subject="point"):
        qs = {"holistic": {"type": "score", "instructions": self.holistic_q.replace("`point`", f"`{subject}`"),
                           "criteria": self.holistic_levels}}
        for i, need in enumerate(self.needs):
            qs[f"need_{i}"] = {"type": "noul", "instructions": need.replace("`point", f"`{subject}")}
        return qs

    def pair_state(self, a, b):
        return {"brief": self.brief, "point_a": self._x(a), "point_b": self._x(b)}

    pair_q = ("Is `point_a` closer to the targets in `brief` than `point_b` is?",
              "Is `point_b` closer to the targets in `brief` than `point_a` is?")


# ---------------------------------------------------------------- HiGHS settings, real solve times

HIGHS_MODELS = {
    "enlight8": "Lights-out puzzle on an 8 by 8 grid; small, highly structured, many symmetric solutions.",
    "fiber": "Fiber-optic network design with fixed-charge binary variables; presolve removes much of it.",
    "mik-250-20-75-1": "Mixed-integer knapsack set with 250 variables; mixed-integer rounding cuts matter.",
    "neos17": "Model from the NEOS server collection; binary variables and many constraints.",
    "pigeon-10": "Pigeonhole problem with 10 holes; famous for symmetry that makes branch and bound slow.",
}
HIGHS_WORDS = {
    "presolve": ("presolve", {"choose": "on", "off": "off"}),
    "mip_heuristic_effort": ("share of effort spent on primal heuristics",
                             {0.0: "none (0)", 0.05: "the default (0.05)", 0.2: "four times the default (0.2)",
                              0.5: "ten times the default (0.5)"}),
    "mip_detect_symmetry": ("symmetry detection", {True: "on", False: "off"}),
    "mip_allow_restart": ("restart after root reductions", {True: "allowed", False: "not allowed"}),
    "mip_pscost_minreliable": ("strong-branching steps before a pseudocost is trusted",
                               {0: "0 (no strong branching)", 4: "4", 8: "8 (default)", 16: "16"}),
    "mip_heuristic_run_feasibility_jump": ("feasibility jump heuristic", {True: "on", False: "off"}),
    "mip_lp_age_limit": ("rounds an inactive cut stays in the LP", {5: "5", 10: "10 (default)", 20: "20"}),
    "mip_allow_cut_separation_at_nodes": ("cut separation inside the tree", {True: "on", False: "root only"}),
}


class Highs:
    name = "highs"
    attributes = list(HIGHS_WORDS)

    def __init__(self, table=HERE / "runs" / "highs_pool.jsonl"):
        from highs_eval import DEFAULT, SPACE
        self.default, self.space = DEFAULT, SPACE
        self.times, self.settings = {}, {}
        rows = [json.loads(l) for l in Path(table).read_text().splitlines()] if Path(table).exists() else []
        for r in rows:
            if r["rep"] == 0:
                self.settings[r["config"]] = r["settings"]
                self.times.setdefault(r["config"], {})[r["instance"]] = r["par2"]
        self.complete = sorted(i for i, t in self.times.items() if len(t) == len(HIGHS_MODELS))
        self.rows = rows

    def pool(self):
        return [self.settings[i] for i in self.complete]

    def true(self, c):
        i = next(i for i in self.complete if self.settings[i] == c)
        times = self.times[i]
        return -float(np.mean([math.log(t + 0.1) for t in times.values()]))  # minus log geometric-mean time

    def describe(self, c, order=None):
        return {HIGHS_WORDS[k][0]: HIGHS_WORDS[k][1][c[k]] for k in (order or HIGHS_WORDS)}

    def state(self, c, variant=False):
        order = list(reversed(HIGHS_WORDS)) if variant else None
        return {"models": HIGHS_MODELS, "settings": self.describe(c, order)}

    holistic_q = ("How long would HiGHS on one thread take to solve all of `models` with `settings`, compared with "
                  "its default settings?")
    holistic_levels = [
        "More than twice as long as with the default settings.",
        "Noticeably longer than with the default settings.",
        "About as long as with the default settings.",
        "Noticeably shorter than with the default settings.",
        "Less than half as long as with the default settings.",
    ]
    needs = []

    def questions(self, c, subject="settings"):
        qs = {"holistic": {"type": "score", "instructions": self.holistic_q.replace("`settings`", f"`{subject}`"),
                           "criteria": self.holistic_levels}}
        for k in HIGHS_WORDS:
            if c[k] != self.default[k]:
                label = HIGHS_WORDS[k][0]
                qs[f"setting_{k}"] = {
                    "type": "score",
                    "instructions": f"How does setting {label} to `{subject}.{label}` change how long HiGHS takes to "
                                    f"solve `models`, compared with the default value {HIGHS_WORDS[k][1][self.default[k]]}?",
                    "criteria": ["It makes HiGHS slower.", "It makes little difference.", "It makes HiGHS faster."]}
        return qs

    def decomposed(self, answers, prefix=""):
        from jev import expected
        return float(sum(expected(a) - 1 for k, a in answers.items() if k.startswith(prefix + "setting_")))

    def pair_state(self, a, b):
        return {"models": HIGHS_MODELS, "settings_a": self.describe(a), "settings_b": self.describe(b)}

    pair_q = ("Would HiGHS on one thread solve all of `models` faster with `settings_a` than with `settings_b`?",
              "Would HiGHS on one thread solve all of `models` faster with `settings_b` than with `settings_a`?")

    def features(self, c):
        out = []
        for k, values in self.space.items():
            out += [1.0 if c[k] == v else 0.0 for v in values]
        return out

    def edits(self, c):
        pool = {self.key(p) for p in self.pool()}
        for k, values in self.space.items():
            for v in values:
                e = {**c, k: v}
                if v != c[k] and self.key(e) in pool:
                    yield e

    def key(self, c):
        return json.dumps(c, sort_keys=True)


class HiddenOffsite(Offsite):
    """The family brief, but the team also has tastes the brief never states.

    Each attribute level gets an unstated effect drawn from N(0, 1.5) with a fixed
    seed, about as large as the stated ones. Jev sees the same brief, so its prior
    is only partly right and the search has to learn the rest from evaluations.
    """

    def __init__(self, name="family_hidden", sd=1.5):
        super().__init__(name, FAMILY_BRIEF, FAMILY_NEEDS, FAMILY_UTILITY)
        rng = np.random.default_rng(99)
        self.hidden = {k: {v: float(rng.normal(0, sd)) for v in values} for k, values in OFFSITE.items()}

    def true(self, c):
        return super().true(c) + sum(self.hidden[k][c[k]] for k in OFFSITE)


class MisledOffsite(Offsite):
    """Jev reads the family brief, but the objective is the sales team's: a wrong prior."""

    def __init__(self):
        super().__init__("misled", FAMILY_BRIEF, FAMILY_NEEDS, FAMILY_UTILITY)
        self.truth = Offsite("sales", SALES_BRIEF, SALES_NEEDS, SALES_UTILITY)

    def true(self, c):
        return self.truth.true(c)


def all_domains():
    return {
        "family": Offsite("family", FAMILY_BRIEF, FAMILY_NEEDS, FAMILY_UTILITY),
        "family_hidden": HiddenOffsite(),
        "family_hidden3": HiddenOffsite("family_hidden3", sd=3.0),
        "misled": MisledOffsite(),
        "sales": Offsite("sales", SALES_BRIEF, SALES_NEEDS, SALES_UTILITY),
        "bread": Bread(),
        "abstract": Abstract(),
        "highs": Highs(),
    }


def sample_pool(domain, n, seed):
    rng = random.Random(seed)
    seen, out = set(), []
    while len(out) < n:
        c = domain.sample(rng)
        if domain.key(c) not in seen:
            seen.add(domain.key(c))
            out.append(c)
    return out
