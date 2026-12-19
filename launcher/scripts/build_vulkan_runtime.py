#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Stage an isolated, experimental Windows Vulkan runtime. Never replace native DLLs."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import tarfile
import tempfile
import urllib.request

PACKAGES = (
    ("HansKristian-Work/vkd3d-proton", "v3.2", "vkd3d-proton-3.2.tar.zst",
     "48c7bec7ce0846d045d97998a66a9d1a34bc7643ef6dae75a3cb81e810d08d9b",
     ("vkd3d-proton-3.2/x64/d3d12.dll", "vkd3d-proton-3.2/x64/d3d12core.dll"),
     ("COPYING", "LICENSE", "AUTHORS")),
    ("doitsujin/dxvk", "v3.2.1", "dxvk-3.2.1.tar.gz",
     "18798917339c189a6b310f7f72a52fb85bbffc3b2c947b7934b5d271e522405c",
     ("dxvk-3.2.1/x64/dxgi.dll", "dxvk-3.2.1/x64/d3d11.dll"), ("LICENSE",)),
)

# Capability detection must see the real adapter, including NVIDIA's DLSS eligibility.
DXVK_CONFIG = "dxgi.hideNvidiaGpu = False\ndxgi.hideAmdGpu = False\ndxgi.hideIntelGpu = False\n"

NVAPI_PACKAGE = (
    "jp7677/dxvk-nvapi", "v0.9.3", "dxvk-nvapi-v0.9.3.tar.gz",
    "284033c38e463ba31d40466d650d0c411df6f64bbf8ed3d19c9ca0cadf31dfd3",
    ("./x64/nvapi64.dll", "./x64/nvofapi64.dll"), ("LICENSE", "README.md"),
)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def download(url, path):
    # Atomic downloads leave an existing verified archive intact on interruption.
    pending = path.with_suffix(path.suffix + ".pending")
    with urllib.request.urlopen(url, timeout=90) as response, pending.open("wb") as output:
        shutil.copyfileobj(response, output)
    pending.replace(path)


def build(native, archives, nvapi=False):
    native = native.resolve(strict=True)
    if not (native / "oceanbay-engine.exe").is_file() or not (native / "shader-replace").is_dir():
        raise ValueError("--native must contain the complete native engine payload")
    if native.name == "vulkan" and native.parent.name == "renderers":
        raise ValueError("Pass the original native folder, not an existing Vulkan runtime")
    destination = native / "renderers/vulkan"
    if destination.exists():
        raise FileExistsError(f"Preserving existing runtime: {destination}")
    archives.mkdir(parents=True, exist_ok=True)
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="vulkan-stage-", dir=destination.parent) as temporary:
        stage = Path(temporary) / "payload"
        shutil.copytree(native, stage, ignore=shutil.ignore_patterns("renderers", "*.pdb"))
        provenance = []
        for repo, tag, filename, digest, members, notices in PACKAGES + ((NVAPI_PACKAGE,) if nvapi else ()):
            archive = archives / filename
            url = f"https://github.com/{repo}/releases/download/{tag}/{filename}"
            if not archive.exists():
                download(url, archive)
            if sha(archive) != digest:
                raise ValueError(f"SHA-256 mismatch: {archive}")
            with tarfile.open(archive, "r:*") as bundle:
                for member in members:
                    entry = bundle.getmember(member)
                    if not entry.isfile():
                        raise ValueError(f"Expected a regular DLL: {member}")
                    with bundle.extractfile(entry) as source, (stage / Path(member).name).open("wb") as target:
                        shutil.copyfileobj(source, target)
            licenses = stage / "licenses" / repo.split("/")[-1]
            licenses.mkdir(parents=True, exist_ok=True)
            for name in notices:
                download(f"https://raw.githubusercontent.com/{repo}/{tag}/{name}", licenses / name)
            provenance.append(dict(repository=f"https://github.com/{repo}", tag=tag, archive=url, sha256=digest,
                                   source=f"https://github.com/{repo}/archive/refs/tags/{tag}.tar.gz"))
        (stage / "dxvk.conf").write_bytes(DXVK_CONFIG.encode("ascii"))
        files = ("oceanbay-engine.exe", "d3d12.dll", "d3d12core.dll", "dxgi.dll", "d3d11.dll", "dxvk.conf")
        if nvapi:
            files += ("nvapi64.dll", "nvofapi64.dll")
        receipt = dict(format="oceanbay-vulkan-runtime", version=1, experimental=True,
                       gameplay_verified=False, nvapi=nvapi, packages=provenance,
                       files={name: sha(stage / name) for name in files})
        (stage / "runtime.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
        stage.rename(destination)
    return destination


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", type=Path, required=True)
    parser.add_argument("--archives", type=Path, required=True)
    parser.add_argument("--nvapi", action="store_true", help="Include the experimental app-local NVIDIA translation bridge")
    args = parser.parse_args()
    print(build(args.native, args.archives, args.nvapi))
