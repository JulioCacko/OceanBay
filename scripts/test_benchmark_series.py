import json
from pathlib import Path
import tempfile
import unittest

from benchmark_series import REQUIRED, ZONES, compare_conditions, conditions, regressions, summarize, verified_settings, verify_capture


class SeriesTests(unittest.TestCase):
    receipt = ("settings.ini: 6 of 101 options set: resolution=2560x1440, upscaler=off, "
               "frame_generation=off, scaling_mode=1/1; fixed by the environment: texture_detail=full")

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name)
        for n, (fps, low) in enumerate([(41, 19), (40, 21), (38, 20)], 1):
            self.run_data = dict(event="result", command="bench", status="complete",
                                 route="virage-reference", folder=str(n), console="series-x",
                                 warmup_pass=True, zones=[
                                     dict(zone=i, part=name, fps=fps, low1=low, samples=300)
                                     for i, name in enumerate(ZONES, 1)])
            self.last = self.folder / f"run-{n}.jsonl"
            self.save()

    def save(self):
        self.last.write_text(json.dumps(self.run_data), encoding="utf-8")

    def test_metrics_and_zones_are_independent(self):
        base = summarize(self.folder)
        self.assertEqual(base["downtown"], {"fps": 40, "low1": 20})
        candidate = summarize(self.folder)
        candidate["downtown"] = {"fps": 38, "low1": 19}
        self.assertEqual(regressions(base, candidate), [])
        candidate["downtown"]["low1"] = 18.99
        candidate["house"]["fps"] = 37.99
        self.assertEqual(regressions(base, candidate), ["downtown.low1", "house.fps"])

    def test_relocated_receipts_and_cache_mismatch(self):
        receipts = self.folder / "captures"
        settings = dict(gpu="card", gpu_driver="driver", save_sha256="save", console="series-x",
                        resolution="2560x1440", upscaler="off", frame_generation="off",
                        ray_tracing="default", reflex="off", frame_rate_cap=0, shaders="ready",
                        pipelines_total=55, pipelines_prepared=2, pipelines_waiting=53)
        for i in range(1, 4):
            path = receipts / str(i)
            path.mkdir(parents=True)
            (path / "session.log").write_text(self.receipt)
            (path / "pipelines.jsonl").write_text('{"zone":2}')
            (path / "bench-settings.json").write_text(json.dumps(settings))
            (path / "bench-plan.json").write_text(json.dumps(
                dict(route=dict(virage_commit="revision", track_sha256="track"))))
        base = conditions(self.folder, receipts)
        compare_conditions(base, base.copy())
        for key in ("pipelines_prepared", "gpu_driver", "save_sha256", "track_sha256"):
            with self.assertRaisesRegex(ValueError, key):
                compare_conditions(base, {**base, key: "changed"})
        (path / "bench-settings.json").write_text(json.dumps(dict(settings, pipelines_prepared=55)))
        with self.assertRaisesRegex(ValueError, "changed between runs"):
            conditions(self.folder, receipts)

    def test_engine_rejected_or_overrode_profile(self):
        log = self.folder / "session.log"
        log.write_text("graphics: graphics.json not applied: expected another format")
        with self.assertRaisesRegex(ValueError, "rejected"):
            verify_capture(self.folder)
        log.write_text("small configuration profile: streamed textures at step 1 of 2")
        with self.assertRaisesRegex(ValueError, "texture reduction"):
            verify_capture(self.folder)
        log.write_text("started")
        with self.assertRaisesRegex(ValueError, "missing engine settings"):
            verify_capture(self.folder)
        for key in ("resolution", "scaling_mode", "upscaler", "frame_generation", "texture_detail"):
            log.write_text(self.receipt.replace(key + "=", key + "=wrong"))
            with self.assertRaisesRegex(ValueError, key):
                verify_capture(self.folder)
        log.write_text(self.receipt)
        events = self.folder / "pipelines.jsonl"
        events.write_text('{"zone":2,"render":[1920,1080],"output":[3840,2160]}')
        with self.assertRaisesRegex(ValueError, "dimensions"):
            verify_capture(self.folder)
        events.write_text('{"zone":2,"render":[2560,1440],"output":[2560,1440]}')
        verify_capture(self.folder)

    def test_engine_and_launcher_agree_on_graphics(self):
        root = Path(__file__).resolve().parents[1]
        engine = root / "engine/crates/ocean-bay-hle/src/settings/graphics_contract.json"
        launcher = root / "launcher/src/launcher/contract/graphics-contract.json"
        self.assertEqual(json.loads(engine.read_bytes()), json.loads(launcher.read_bytes()))

    def test_reject_bad_runs(self):
        for key, bad in (("folder", "1"), ("status", "incomplete"), ("console", "series-s"),
                         ("warmup_pass", False), ("zones", self.run_data["zones"][:-1])):
            with self.subTest(field=key):
                original = self.run_data[key]
                self.run_data[key] = bad
                self.save()
                with self.assertRaises(ValueError):
                    summarize(self.folder)
                self.run_data[key] = original

    def test_reject_invalid_metrics(self):
        for bad in (None, float("nan"), 0, -1):
            self.run_data["zones"][0]["low1"] = bad
            self.save()
            with self.assertRaises(ValueError):
                summarize(self.folder)

    def test_compare_checks_all_settings(self):
        for i in range(1, 4):
            (self.folder / f"settings-{i}.json").write_text(json.dumps({"settings": REQUIRED}))
        self.assertEqual(verified_settings(self.folder), REQUIRED)
        path = self.folder / "settings-2.json"
        path.write_text(json.dumps({"settings": dict(REQUIRED, frame_rate="30")}))
        with self.assertRaises(ValueError):
            verified_settings(self.folder)
        for i in range(1, 4):
            (self.folder / f"settings-{i}.json").write_text(
                json.dumps({"settings": dict(REQUIRED, scaling_mode="2/3")}))
        with self.assertRaises(ValueError):
            verified_settings(self.folder)


if __name__ == "__main__":
    unittest.main()
