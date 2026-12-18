import json
from pathlib import Path
import tempfile
import unittest
import re

from benchmark_weather import PRESETS, stage, verify


class WeatherTests(unittest.TestCase):
    def test_presets_match_pinned_component(self):
        source = (Path(__file__).resolve().parents[1] /
                  "third-party/variable-weather-everywhere/src/brain.rs").read_text()
        constants = {name: int(value.replace("_", ""), 16) for name, value in
                     re.findall(r"pub const ([A-Z_]+): u32 = 0x([0-9A-Fa-f_]+);", source)}
        for name, value in PRESETS.items():
            key = re.sub(r"(?<=[a-z])(?=[A-Z])", "_", name).upper()
            self.assertEqual(value, constants[key], name)
        self.assertEqual(len(PRESETS), 14)

    def test_six_zone_variants_preserve_route_and_isolate_state(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            dll = root / "component.dll"
            dll.write_bytes(b"test fixture")
            parts = [dict(part=str(i), start="1 2 3", seconds=60) for i in range(6)]
            plan = dict(format="oceanbay-virage-plan", route=dict(name="six", parts=parts),
                        passes=[dict(zone=i + 1) for i in range(6)])
            for preset in PRESETS:
                run = root / preset
                run.mkdir()
                (run / "bench-plan.json").write_text(json.dumps(plan))
                result = stage(run, dll, preset)
                saved = json.loads((run / "bench-plan.json").read_text())
                self.assertEqual(saved["route"]["parts"], parts)
                self.assertTrue(saved["route"]["variant"])
                self.assertIn(preset.lower(), saved["route"]["name"])
                settings = json.loads((run / "bench-settings.json").read_text())
                self.assertEqual(settings["route"], saved["route"]["name"])
                self.assertEqual(sum(k.startswith("BENCHMARK_P") for k in result["environment"]), 12)
                self.assertFalse(verify(run)["verified"])
                with self.assertRaises(FileExistsError):
                    stage(run, dll, preset)

    def test_wet_weather_requires_real_rain_and_no_mission(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "weather.json").write_text(json.dumps(dict(preset="Rain")))
            folder = root / "weather-local/OceanBay/mods"
            folder.mkdir(parents=True)
            log = folder / "VarIableWeather.log"
            sample = ('status: rain at the camera 0.50 (rain fix: 6 types), '
                      'mission no, quiet false, holding Some("Rain"), 0 faults\n')
            for content, expected in ((sample, False), (sample * 2, True),
                                      (sample.replace("0.50", "0.00") * 2, False),
                                      (sample.replace("mission no", "mission yes") * 2, False),
                                      (sample.replace("0 faults", "1 faults") * 2, False)):
                log.write_text(content)
                self.assertEqual(verify(root)["verified"], expected)


if __name__ == "__main__":
    unittest.main()
