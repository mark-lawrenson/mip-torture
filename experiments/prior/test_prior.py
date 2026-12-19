import os
import subprocess
import sys
import unittest
from unittest.mock import patch

import prior


class PriorTest(unittest.TestCase):
    def test_missing_key_preserves_keyword_evidence(self):
        cmd = [sys.executable, "-B", prior.__file__, "prepared nodes per worker"]
        env = dict(os.environ, TYPESAFE_API_KEY="")
        offline = subprocess.check_output(cmd, env=env, text=True)
        fallback = subprocess.run(
            cmd + ["--jev"], env=env, capture_output=True, text=True, check=True
        )
        self.assertIn("1.235×", offline)
        self.assertEqual(fallback.stdout, offline)
        self.assertIn("using keywords", fallback.stderr)

    def test_repair_is_relevant_even_when_not_a_repeat(self):
        repeat = {"mechanism": 0.95, "waste": 0.9, "new": 0.1, "repair": 0.05}
        repair = dict(repeat, repair=0.95)
        self.assertGreater(prior.relevance(repair), prior.relevance(repeat))
        self.assertLess(prior.overlap(repair), prior.overlap(repeat))
        self.assertLess(prior.overlap(dict(repeat, new=0.8)), prior.overlap(repeat))

    def test_partial_failure_discards_all_scores(self):
        with (
            patch.dict(os.environ, TYPESAFE_API_KEY="test"),
            patch.dict(
                sys.modules, typesafe_sdk=unittest.mock.MagicMock(TypeSafeError=RuntimeError)
            ),
            patch("prior.judge", side_effect=[({"mechanism": 1}, 42), TimeoutError()]) as judge,
            patch("sys.stderr"),
        ):
            self.assertEqual(prior.rerank("cuts", {1: {}, 2: {}}, [1, 2]), {})
            self.assertEqual(judge.call_count, 2)
