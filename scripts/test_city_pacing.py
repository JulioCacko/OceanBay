import unittest

from city_pacing import analyze


def drive(count=9000, step=100, fg=False, delays=None):
    tick = 0
    for i in range(count + 1):
        yield dict(qpc_ticks=tick, qpc_hz=3000, swap_chain="a", generated="0")
        if fg:
            yield dict(qpc_ticks=tick + step // 2, qpc_hz=3000, swap_chain="a", generated="1")
        tick += (delays or {}).get(i, step)


class CityTests(unittest.TestCase):
    def test_exact_rates(self):
        self.assertTrue(analyze(drive(), False)["passed"])
        result = analyze(drive(fg=True), True)
        self.assertTrue(result["passed"])
        self.assertEqual((result["rendered_fps"], result["presented_fps"]), (30, 60))
        self.assertFalse(analyze(drive(), True)["passed"])

    def test_boundary(self):
        for count in (90, 91):
            delays = {i: 121 for i in range(count)}
            delays.update({i+count: 79 for i in range(count)})
            self.assertEqual(analyze(drive(delays=delays), False)["passed"], count == 90)

    def test_interpolation_cannot_hide_freeze(self):
        result = analyze(drive(10000, 90, True, {42: 301}), True)
        self.assertFalse(result["passed"])
        self.assertEqual(result["over_100ms"], 1)
        self.assertEqual(analyze(drive(10000, 90, True, {42: 300}), True)["over_100ms"], 0)

    def test_invalid(self):
        for rows in (drive(8999), drive(fg=True), drive(delays={11: 0})):
            with self.assertRaises(ValueError):
                analyze(rows, False)
