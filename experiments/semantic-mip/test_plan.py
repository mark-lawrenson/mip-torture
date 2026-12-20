import json
import sys
import tempfile
import tomllib
import unittest
from collections import Counter
from pathlib import Path
from unittest.mock import patch

import httpx2
from typesafe_sdk import TypeSafeClient

import plan


class PlannerTest(unittest.TestCase):
    def test_uncertainty_keeps_every_family_level(self):
        answers = dict.fromkeys(plan.TARGETS, 0.1)
        answers.update(integer_rounding=0.5, row_feasibility=0.7)
        self.assertEqual(plan.mechanisms(answers), [])
        self.assertEqual(plan.batteries(answers)["v1"], [])
        self.assertEqual(plan.batteries(answers)["v2"], plan.batteries(answers)["all"])
        for invalid in ({}, answers | {"integer_rounding": True}, answers | {"objective_cutoff": 1.1}):
            with self.assertRaises(ValueError):
                plan.mechanisms(invalid)

    def test_sdk_round_trip_offline(self):
        diff = "diff --git a/check.cpp b/check.cpp\n@@ -1 +1 @@\n-return lb;\n+return ceil(lb);\n"
        answers = dict.fromkeys(plan.TARGETS, 0.1)
        answers.update(row_feasibility=0.8, clique_fixing=0.9)

        def respond(request):
            body = json.loads(request.content)
            self.assertEqual(body, json.loads((out / "request.json").read_text()))
            self.assertEqual(body["state"]["cpp_diff"], diff)
            self.assertEqual(body["questions"].keys(), answers.keys())
            return httpx2.Response(200, json={
                "model": body["model"], "usage": {},
                "answers": {k: {"type": "noul", "noul": v} for k, v in answers.items()},
            })

        with tempfile.TemporaryDirectory() as tmp:
            source, out = Path(tmp) / "change.diff", Path(tmp) / "out"
            source.write_text(diff)
            client = TypeSafeClient(api_key="test", transport=httpx2.MockTransport(respond), compression=False)
            with patch.object(plan, "TypeSafeClient", return_value=client), patch.object(
                sys, "argv", ["plan.py", str(source), str(out), "--live"]
            ):
                plan.main()
            self.assertEqual(json.loads((out / "answers.json").read_text()), answers | {"model": plan.MODEL})
            light = tomllib.loads(plan.LIGHT.read_text())
            read = lambda name: tomllib.loads((out / f"{name}.toml").read_text())
            self.assertEqual(read("v1"), light | {"families": ["big-m", "cycle-cutoff", "odd-cycles", "tolerance-trap"]})
            weights = Counter(read("v2")["families"])
            chosen = {"near-miss", "tolerance-trap", "big-m", "clique-packing", "odd-cycles", "planted-optimum"}
            self.assertEqual(set(weights), set(plan.GATE_FAMILIES + plan.EXTRA_FAMILIES))
            self.assertEqual({name for name, count in weights.items() if count == plan.WEIGHT}, chosen)
            self.assertEqual(set(weights.values()), {1, plan.WEIGHT})
            self.assertEqual(set(read("focus")["families"]), chosen)


if __name__ == "__main__":
    unittest.main()
