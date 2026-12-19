import json
from pathlib import Path
import unittest

from selector import select


class SelectionTest(unittest.TestCase):
    def setUp(self):
        self.case = {"rows": 64, "columns": 80, "binary_columns": 80}
        self.response = json.loads(Path(__file__).with_name("simulated.json").read_text())
        self.history = {
            "pairs": 300, "outside": 0, "verdict": "faster",
            "failed": {"baseline": 0, "candidate": 0},
            "unsolved": {"baseline": 0, "candidate": 0},
            "seconds": {"baseline": 2, "candidate": 1},
        }

    def profile(self):
        return select(self.case, self.history, self.response)[0]

    def test_matched_batch_within_size(self):
        self.assertEqual(self.profile(), "highs-fast")
        self.case["rows"] += 1
        self.assertEqual(self.profile(), "highs")

    def test_formulation_score_cannot_override_column_types(self):
        for count in (0, 79, None):
            self.case["binary_columns"] = count
            self.assertEqual(self.profile(), "highs")

    def test_each_judgment_must_clear_threshold(self):
        answers = self.response["answers"]
        for key, field, value in [
            ("priority_stated", "noul", 0.7),
            ("priority", "probabilities", {"batch": 0.1, "individual": 0.9}),
            ("match", "probabilities", {"0": 0.4, "1": 0, "2": 0.6}),
        ]:
            old = answers[key][field]
            answers[key][field] = value
            self.assertEqual(self.profile(), "highs", key)
            answers[key][field] = old

    def test_geometric_win_can_lose_total_time(self):
        self.history["seconds"]["candidate"] = 3
        self.assertEqual(self.profile(), "highs")

    def test_failure_vetoes_win(self):
        self.history["failed"]["candidate"] = 1
        self.assertEqual(self.profile(), "highs")

    def test_api_error_is_not_a_vote(self):
        self.response = {"error": "unavailable"}
        with self.assertRaises(KeyError):
            self.profile()
