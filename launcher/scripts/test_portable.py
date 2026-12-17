"""Windows relocation smoke test using the release launcher and synthetic data."""

import os
from pathlib import Path
import subprocess
import tempfile
import unittest
import zipfile

from package_windows import ROOT, portable_zip


class PortableTests(unittest.TestCase):
    def test_move(self):
        release = ROOT / "target" / "release"
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            payload = root / "payload.zip"
            output = root / "portable.zip"
            with zipfile.ZipFile(payload, "w") as archive:
                for src, dst in (("oceanbay-launcher.exe", "OceanBay.exe"),
                                 ("oceanbay.exe", "oceanbay-cli.exe"),
                                 ("oceanbay-desktop.exe", "oceanbay-desktop.exe")):
                    archive.write(release / src, dst)
            portable_zip(payload, output)
            with zipfile.ZipFile(output) as archive:
                archive.extractall(root)
            original = root / "OceanBay"
            moved = root / "moved copy"
            outside = root / "installed"
            env = dict(os.environ, OCEANBAY_PROFILE_DIR=str(outside),
                       OCEANBAY_DATA_DIR=str(outside / "data"),
                       OCEANBAY_CACHE_DIR=str(outside / "cache"), OCEANBAY_TEST_HEADLESS="1")
            for folder in (original, moved):
                result = subprocess.run([folder / "App/oceanbay-desktop.exe", "--self-test", "portableStorage"],
                                        cwd=root, env=env, capture_output=True, timeout=45)
                self.assertEqual(result.returncode, 0, result.stderr.decode(errors="replace"))
                local = folder / "PlayerData/Local/OceanBay"
                files = [local / "profiles/0123456789ab/data/7952987A" / name
                         for name in ("achievements.txt", "saves/slot")]
                files.append(local / "cache/test")
                settings = folder / "PlayerData/Roaming/OceanBay/settings"
                self.assertTrue(settings.is_file())
                self.assertFalse(outside.exists())
                if folder == original:
                    for path in files:
                        path.parent.mkdir(parents=True, exist_ok=True)
                        path.write_bytes(b"synthetic")
                    original.rename(moved)
                else:
                    self.assertFalse(original.exists())
                    for path in files:
                        self.assertEqual(path.read_bytes(), b"synthetic")


if __name__ == "__main__":
    unittest.main()
