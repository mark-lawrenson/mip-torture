import unittest

from semantic import direction


class DirectionTest(unittest.TestCase):
    def test_ratio_intervals(self):
        for text, expected in [
            ("CI 0.72 to 0.99", "Improvement"),
            ("[1.01, 1.30]", "Regression"),
            ("(0.99–1.04)", "includes parity"),
            ("1.14 ± 0.14", "includes parity"),
            ("0.92 plus or minus 0.08", "includes parity"),
            ("1.08 +/- 0.02", "Regression"),
        ]:
            with self.subTest(text=text):
                self.assertIn(expected, direction("Candidate/base time ratio " + text)["direction"])
        self.assertIn("includes parity", direction({"measurement": {"low": 1, "high": 1.2}})["direction"])
        interval = direction("On/off time 0.97 ± 0.03")
        self.assertEqual((interval["low"], interval["high"]), ("0.94", "1.00"))

    def test_abstains(self):
        for text in [
            "Time ratio [0.8, 0.9]", "Base over candidate time CI 0.8 to 0.9",
            "Candidate/base throughput [1.1,1.2]", "On/off time ratio 0.9 ± 5%",
            "Candidate/base time 21 ± 3 seconds", "Time candidate/base CI 1.2 to 0.9",
            "On/off time ratio [0.8,0.9] and [1.1,1.2]", "On/off time ratio [0.9,1.2,1.3]",
            "On/off time ratio 1.4, standard deviation 0.1 to 0.4",
        ]:
            with self.subTest(text=text):
                self.assertIsNone(direction(text))


if __name__ == "__main__":
    unittest.main()
