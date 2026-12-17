import json
import hashlib
from pathlib import Path
import unittest
import wave


ROOT = Path(__file__).resolve().parents[1]


def luminance(value):
    rgb = [int(value[-6:][i:i + 2], 16) / 255 for i in (0, 2, 4)]
    linear = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in rgb]
    return sum(x * y for x, y in zip(linear, (0.2126, 0.7152, 0.0722)))


class IdentityTests(unittest.TestCase):
    def test_selected_achievement_sound_matches_source(self):
        folder = ROOT / "assets/achievements"
        source = json.loads((folder / "sound-source.json").read_bytes())
        for extension in ("mp3", "wav"):
            self.assertEqual(hashlib.sha256((folder / ("unlock." + extension)).read_bytes()).hexdigest(),
                             source[extension + "_sha256"])
        with wave.open(str(folder / "unlock.wav"), "rb") as audio:
            self.assertEqual((audio.getnchannels(), audio.getsampwidth(), audio.getframerate()), (2, 2, 44100))
            self.assertGreater(audio.getnframes(), 0)

    def test_approved_logo_runtime_assets_match(self):
        source = json.loads((ROOT / "docs/rewrite/design-sources.json").read_bytes())["baylink"]
        for name, key in (("assets/brand/oceanbay-symbol.svg", "symbol_sha256"),
                          ("launcher/assets/launcher/oceanbay-symbol.svg", "symbol_sha256"),
                          ("engine/assets/brand/oceanbay-alpha.bin", "mask_sha256"),
                          ("assets/brand/oceanbay.ico", "icon_sha256"),
                          ("launcher/assets/launcher/oceanbay.ico", "icon_sha256"),
                          ("engine/apps/ocean-bay-engine/assets/oceanbay.ico", "icon_sha256")):
            with self.subTest(asset=name):
                self.assertEqual(hashlib.sha256((ROOT / name).read_bytes()).hexdigest(), source[key])
        self.assertEqual(len((ROOT / "engine/assets/brand/oceanbay-alpha.bin").read_bytes()), 65536)

    def test_pinned_fonts_match_both_runtime_copies(self):
        source = json.loads((ROOT / "docs/rewrite/design-sources.json").read_bytes())["mona_sans"]
        for name, item in source["files"].items():
            for folder in ("launcher/assets/launcher/fonts", "engine/assets/fonts"):
                with self.subTest(font=name, folder=folder):
                    self.assertEqual(hashlib.sha256((ROOT / folder / name).read_bytes()).hexdigest(),
                                     item["sha256"])

    def test_game_navigation_is_localized(self):
        locales = ROOT / "launcher/src/launcher/locales"
        for code in ("en", "fr", "de", "es", "it", "pl", "pt-BR", "ru", "zh-CN"):
            values = json.loads((locales / (code + ".json")).read_bytes())
            for key in [f"oceanTab{i}" for i in range(7)] + ["oceanGameHelp"]:
                with self.subTest(language=code, key=key):
                    self.assertTrue(values[key].strip())

    def test_launcher_and_engine_share_design(self):
        self.assertEqual((ROOT / "launcher/design/tokens.json").read_bytes(),
                         (ROOT / "engine/assets/design/tokens.json").read_bytes())

    def test_core_text_contrast(self):
        design = json.loads((ROOT / "launcher/design/tokens.json").read_bytes())
        for theme in ("dark", "light"):
            palette = design["color"][theme]
            for ink, background in (("ink", "surface"), ("muted", "surface"),
                                    ("faint", "surface"), ("accentInk", "accent"),
                                    ("accentLine", "base")):
                with self.subTest(theme=theme, ink=ink, background=background):
                    low, high = sorted(luminance(palette[k]["value"]) for k in (ink, background))
                    self.assertGreaterEqual((high + 0.05) / (low + 0.05), 4.5)
