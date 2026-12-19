# SPDX-License-Identifier: GPL-3.0-or-later
import io
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

import build_vulkan_runtime as runtime


class PackagingChecks(unittest.TestCase):
    def test_dxvk_includes_the_splash_d3d11_runtime(self):
        self.assertIn("dxvk-3.2.1/x64/d3d11.dll", runtime.PACKAGES[1][4],
                      "The Vulkan splash must not mix native D3D11 with DXVK's DXGI")

    def test_isolation_hash_rejection_and_existing_runtime_preservation(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            native = root / "native"
            (native / "shader-replace").mkdir(parents=True)
            (native / "oceanbay-engine.exe").write_bytes(b"engine")
            (native / "d3d12.dll").write_bytes(b"original")
            archives = root / "archives"
            archives.mkdir()
            archive = archives / "fixture.tar.gz"
            members = tuple("fixture/x64/" + name for name in ("d3d12.dll", "d3d12core.dll", "dxgi.dll", "d3d11.dll"))
            with tarfile.open(archive, "w:gz") as bundle:
                for member in members:
                    entry = tarfile.TarInfo(member)
                    entry.size = 7
                    bundle.addfile(entry, io.BytesIO(b"wrapper"))
            package = ("example/runtime", "v1", archive.name, "0" * 64, members, ())
            with patch.object(runtime, "PACKAGES", (package,)):
                with self.assertRaisesRegex(ValueError, "SHA-256 mismatch"):
                    runtime.build(native, archives)
            self.assertFalse((native / "renderers/vulkan").exists())
            package = (*package[:3], runtime.sha(archive), *package[4:])
            with patch.object(runtime, "PACKAGES", (package,)):
                destination = runtime.build(native, archives)
                self.assertEqual((destination / "d3d12.dll").read_bytes(), b"wrapper")
                self.assertEqual((destination / "d3d11.dll").read_bytes(), b"wrapper")
                self.assertIn("dxgi.hideNvidiaGpu = False", (destination / "dxvk.conf").read_text())
                self.assertEqual((native / "d3d12.dll").read_bytes(), b"original")
                self.assertEqual((native / "oceanbay-engine.exe").read_bytes(), b"engine")
                with self.assertRaises(FileExistsError):
                    runtime.build(native, archives)
                self.assertTrue((destination / "runtime.json").is_file())


if __name__ == "__main__":
    unittest.main()
