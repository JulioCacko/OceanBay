import unittest

from benchmark_pressure import busy_times, pacing


class PressureTests(unittest.TestCase):
    def test_exact_pacing_thresholds(self):
        rows = [dict(qpc_ticks=10**16 + t, qpc_hz=10000) for t in (0, 400, 801, 1801, 2802)]
        self.assertEqual(pacing(rows), dict(present_intervals=4, present_gaps_within_40ms=1,
                         percent_within_40ms=25, present_gaps_over_100ms=1,
                         worst_present_gap_ms=100.1))

    def test_invalid_clock(self):
        for t, hz in ((0, 10), (-1, 10), (1, 11), (1, 0)):
            with self.assertRaises(ValueError):
                pacing([dict(qpc_ticks=0, qpc_hz=10), dict(qpc_ticks=t, qpc_hz=hz)])

    def test_unavailable_timings(self):
        rows = [{"gpu": x} for x in ("", "2", "0", " ")]
        self.assertEqual(busy_times(rows, "gpu"), (1.0, 2))
        self.assertEqual(busy_times(rows[:1], "gpu"), (None, 1))

    def test_invalid_timings(self):
        for value in ("nan", "inf", "-1", "invalid"):
            with self.assertRaises(ValueError):
                busy_times([{"gpu": value}], "gpu")
