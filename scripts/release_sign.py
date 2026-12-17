"""Windows-only OceanBay release signing. Private identity stays under current-user DPAPI."""

import argparse
import base64
import ctypes as c
import hashlib
import json
import os
from pathlib import Path
import re
import zipfile


ROOT = Path(__file__).resolve().parents[1]
PUBLIC = ROOT / "launcher" / "src" / "launcher" / "release-key.txt"
PRIVATE = Path(os.environ["LOCALAPPDATA"]) / "OceanBaySigning" / "release.dpapi"
DOMAIN = b"kvupd-pq1\0"
SIZE = c.c_size_t
PTR = c.c_void_p


class Blob(c.Structure):
    _fields_ = [("length", c.c_uint32), ("data", PTR)]


def protect(buffer, length, decrypt=False):
    crypt = c.WinDLL("crypt32", use_last_error=True)
    method = crypt.CryptUnprotectData if decrypt else crypt.CryptProtectData
    method.argtypes = [c.POINTER(Blob), PTR, PTR, PTR, PTR, c.c_uint32, c.POINTER(Blob)]
    release = c.WinDLL("kernel32").LocalFree
    release.argtypes = [PTR]
    release.restype = PTR
    source = Blob(length, c.addressof(buffer))
    output = Blob()
    if not method(c.byref(source), None, None, None, None, 1, c.byref(output)):
        raise c.WinError(c.get_last_error())
    try:
        data = c.create_string_buffer(output.length)
        c.memmove(data, output.data, output.length)
        return data
    finally:
        c.memset(output.data, 0, output.length)
        release(output.data)


class Identity:
    def __init__(self, path, create=False):
        self.dll = c.CDLL(str(ROOT / "launcher/target/release/oceanbay_pq.dll"))
        if self.dll.kvpq_abi() != 1:
            raise RuntimeError("Unsupported signature library")
        self.dll.kvpq_identity_new.argtypes = [PTR, SIZE, c.POINTER(SIZE)]
        self.dll.kvpq_identity_public.argtypes = [PTR, SIZE, PTR, PTR, PTR]
        self.dll.kvpq_sign.argtypes = [PTR, SIZE, PTR, SIZE, PTR]
        self.dll.kvpq_verify.argtypes = [PTR, PTR, PTR, SIZE, PTR, SIZE]
        if path.resolve().is_relative_to(ROOT):
            raise ValueError("Identity storage must be outside the source tree")
        if create:
            path.parent.mkdir(parents=True, exist_ok=True)
            secret = c.create_string_buffer(16384)
            length = SIZE()
            try:
                if self.dll.kvpq_identity_new(secret, len(secret), c.byref(length)):
                    raise RuntimeError("Key generation failed")
                encrypted = protect(secret, length.value)
                with path.open("xb") as out:
                    out.write(encrypted.raw)
            finally:
                c.memset(secret, 0, len(secret))
        encrypted = path.read_bytes()
        self.key = protect(c.create_string_buffer(encrypted), len(encrypted), True)
        ed, ml, kid = (c.create_string_buffer(n) for n in (32, 1952, 16))
        if self.dll.kvpq_identity_public(self.key, len(self.key), ed, ml, kid):
            self.close()
            raise RuntimeError("Invalid identity")
        self.ed, self.ml = ed.raw, ml.raw
        self.public = base64.b64encode(self.ed + self.ml).decode("ascii")

    def close(self):
        c.memset(self.key, 0, len(self.key))

    def envelope(self, document):
        payload = json.dumps(document, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()
        message = DOMAIN + payload
        sig = c.create_string_buffer(3373)
        if self.dll.kvpq_sign(self.key, len(self.key), message, len(message), sig):
            raise RuntimeError("Signing failed")
        if self.dll.kvpq_verify(self.ed, self.ml, message, len(message), sig, len(sig)):
            raise RuntimeError("Signature did not verify")
        return {"payload": base64.b64encode(payload).decode(),
                "signatures": [{"key": "pq1", "sig": base64.b64encode(sig.raw).decode()}]}


def artifact(path):
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,199}", path.name) or ".." in path.name:
        raise ValueError("Invalid asset name")
    with path.open("rb") as stream:
        size = os.fstat(stream.fileno()).st_size
        if not 0 < size <= 8 << 30:
            raise ValueError("Invalid asset size")
        return dict(path=path.name, size=size, sha256=hashlib.file_digest(stream, "sha256").hexdigest())


def verify_portable(package, files):
    expected = {"OceanBay/App/" + f["path"]: f for f in files}
    with zipfile.ZipFile(package) as archive:
        marker = False
        for entry in archive.infolist():
            if entry.filename == "OceanBay/App/OceanBay.portable" and not marker:
                if entry.file_size != 2 or archive.read(entry) != b"1\n":
                    raise ValueError("Invalid portable marker")
                marker = True
                continue
            item = expected.pop(entry.filename, None)
            if item is None or entry.file_size != item["size"]:
                raise ValueError(f"Unexpected portable file: {entry.filename}")
            with archive.open(entry) as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != item["sha256"]:
                    raise ValueError(f"Portable file differs from installer tree: {entry.filename}")
        if expected or not marker:
            raise ValueError("Incomplete portable ZIP")


def sign(identity, args):
    if PUBLIC.read_text(encoding="ascii").strip() != identity.public:
        raise ValueError("The local key does not match the launcher key")
    version = (ROOT / "VERSION").read_text().strip()
    if not re.fullmatch(r"\d+\.\d+\.\d+", version) or args.sequence < 1:
        raise ValueError("Stable release and positive sequence required")
    files = []
    for path in sorted(args.tree.rglob("*")):
        if path.is_symlink() or (path.stat(follow_symlinks=False).st_file_attributes & 1024):
            raise ValueError("Links are not allowed in the release tree")
        if path.is_file():
            name = path.relative_to(args.tree).as_posix()
            if name.split("/")[0].casefold() == "playerdata" or path.suffix.lower() in {".dpapi", ".pdb"}:
                raise ValueError("Private data in release tree")
            with path.open("rb") as stream:
                size = path.stat().st_size
                files.append(dict(path=name, size=size, blob_size=max(size, 1),
                                  sha256=hashlib.file_digest(stream, "sha256").hexdigest()))
    if not {"OceanBay.exe", "oceanbay-desktop.exe", "oceanbay-files.json", "oceanbay-cli.exe",
            "oceanbay_pq.dll", "native/oceanbay-engine.exe", "native/oceanbay-watch.exe"} <= {f["path"] for f in files}:
        raise ValueError("Incomplete release tree")
    if len(files) > 20000 or len(set(f["path"].casefold() for f in files)) != len(files):
        raise ValueError("Too many files or ambiguous Windows paths")
    verify_portable(args.package, files)
    manifest = dict(format=1, product="oceanbay", channel="stable", version=version,
                    sequence=args.sequence, rollout=100, files=files,
                    notes=json.loads(args.notes.read_text(encoding="utf-8")))
    for role in ("installer", "package", "proton"):
        asset = artifact(getattr(args, role))
        manifest[role] = asset
    if len({manifest[k]["path"].casefold() for k in ("installer", "package", "proton")}) != 3:
        raise ValueError("Release assets must have distinct names")
    documents = {"stable.json": identity.envelope(manifest)}
    if len(json.dumps(documents["stable.json"])) > 4 << 20:
        raise ValueError("Manifest exceeds the launcher size limit")
    for role in ("installer", "package", "proton"):
        asset = manifest[role]
        documents[asset["path"] + ".sig"] = identity.envelope(
            dict(product="oceanbay", version=version, channel="stable", role=role, **asset))
    args.out.mkdir(parents=True, exist_ok=False)
    for name, doc in documents.items():
        (args.out / name).write_text(json.dumps(doc), encoding="ascii")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("init")
    release = sub.add_parser("sign")
    for key in ("tree", "notes", "installer", "package", "proton", "out"):
        release.add_argument("--" + key, type=Path, required=True)
    release.add_argument("--sequence", type=int, required=True)
    args = parser.parse_args()
    if args.command == "init" and PUBLIC.exists():
        raise SystemExit("Public key already provisioned")
    identity = Identity(PRIVATE, create=args.command == "init" and not PRIVATE.exists())
    try:
        if args.command == "init":
            with PUBLIC.open("x", encoding="ascii") as out:
                out.write(identity.public + "\n")
        else:
            sign(identity, args)
    finally:
        identity.close()
