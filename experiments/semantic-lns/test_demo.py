import unittest
from pathlib import Path

from collect import load
from demo import START, choose, cost, repair
from screen import RULES, Schedule


class RepairTest(unittest.TestCase):
    def test_abstain_at_threshold(self):
        self.assertEqual(repair(choose({3: 0.1, 4: 0.7, 5: 0.5})), START)

    def test_only_the_selected_pair_moves(self):
        plan = repair(choose({3: 0.8, 4: 0.9, 5: 0.1}))
        self.assertEqual(plan, (0, 1, 1, 0, 1, 0))
        self.assertEqual(cost(plan), 26)

    def test_overtime_outweighs_travel_savings(self):
        self.assertEqual(cost(START), 41)
        for partner in (3, 5):
            self.assertEqual(repair(partner), START)


class ScreenTest(unittest.TestCase):
    def test_equal_neighbourhood_budgets(self):
        scores = load(Path(__file__).with_name("jev.jsonl"))
        schedule = Schedule(37)
        for rule in RULES:
            for order in schedule.orders:
                free = schedule.select(schedule.start, order, scores, rule)
                self.assertEqual(free[0], order[0])
                self.assertEqual(len(set(free)), 6)
                self.assertEqual(len(schedule.start.intersection(free)), 3)

    def test_semantic_ranking_uses_anchor_row(self):
        schedule = Schedule(0)
        scores = [[0] * 24 for _ in range(24)]
        scores[0] = [j / 24 for j in range(24)]
        plan = frozenset(range(12))
        self.assertEqual(
            schedule.select(plan, list(range(24)), scores, "jev"),
            [0, 11, 10, 23, 22, 21],
        )
