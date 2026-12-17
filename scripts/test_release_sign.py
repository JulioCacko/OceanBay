import base64
from pathlib import Path
import tempfile
import unittest
import zipfile

from release_sign import DOMAIN, Identity, artifact, verify_portable


class SigningTests(unittest.TestCase):
    def test_ephemeral_identity(self):
        with tempfile.TemporaryDirectory() as work:
            path = Path(work) / "test.dpapi"
            identity = Identity(path, create=True)
            try:
                public = identity.public
                signed = identity.envelope({"product": "test", "sequence": 1})
            finally:
                identity.close()
            reopened = Identity(path)
            try:
                self.assertEqual(public, reopened.public)
                message = DOMAIN + base64.b64decode(signed["payload"])
                signature = base64.b64decode(signed["signatures"][0]["sig"])

                def verify(data, sig):
                    return reopened.dll.kvpq_verify(reopened.ed, reopened.ml, data, len(data), sig, len(sig))

                self.assertEqual(verify(message, signature), 0)
                self.assertNotEqual(verify(message + b"x", signature), 0)
                for pos in (0, 64):
                    altered = bytearray(signature)
                    altered[pos] ^= 1
                    self.assertNotEqual(verify(message, bytes(altered)), 0)
            finally:
                reopened.close()

    def test_portable_matches_tree(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            payload = folder / "oceanbay-files.json"
            payload.write_bytes(b"[]\n")
            item = artifact(payload)
            package = folder / "test.zip"
            with zipfile.ZipFile(package, "w") as archive:
                archive.writestr("OceanBay/App/OceanBay.portable", b"1\n")
                archive.write(payload, "OceanBay/App/" + payload.name)
            verify_portable(package, [item])
            for changed in (dict(item, sha256="0" * 64), dict(item, size=4), dict(item, path="other")):
                with self.assertRaises(ValueError):
                    verify_portable(package, [changed])


if __name__ == "__main__":
    unittest.main()
