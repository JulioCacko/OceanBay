"""Build an optional OceanBay menu against an exact SumoNoir source revision."""
import argparse
import io
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

HERE = Path(__file__).resolve().parent
ASSETS = HERE.parents[2] / "assets" / "achievements"
REVISION = "71be7ad933369174cb73142eabab5e5057b38d83"


def build(checkout: Path, output: Path):
    if output.exists():
        raise FileExistsError(output)
    # Use the pinned Git tree only. Never modify the caller's checkout.
    archive = subprocess.check_output([
        "git", "-C", str(checkout), "-c", "core.autocrlf=false",
        "archive", "--format=tar", REVISION,
    ])
    with tempfile.TemporaryDirectory(prefix="oceanbay-menu-") as work:
        root = Path(work)
        with tarfile.open(fileobj=io.BytesIO(archive)) as source:
            source.extractall(root, filter="data")
        subprocess.run(["git", "apply", str(HERE / "oceanbay.patch")], cwd=root, check=True)
        pack = root / "pack/achievements"
        (pack / "pack.ini").write_text("name = OceanBay\nversion = 2\n", encoding="utf-8")
        catalog = (ASSETS / "achievements.txt").read_text(encoding="utf-8").splitlines()
        scores = {row[0]: row[4] for row in (line.split("\t") for line in catalog) if row[0] != "-"}
        if set(scores) != {str(i) for i in range(1, 55)}:
            raise ValueError("Expected 54 mapped achievement IDs")
        shutil.copyfile(ASSETS / "achievements.txt", root / "catalog.tsv")
        icons = root / "icons"
        icons.mkdir()
        for i in range(1, 55):
            shutil.copyfile(ASSETS / "icons" / f"{i:02}.png", icons / f"{i}.png")
        shutil.copyfile(ASSETS / "unlock.wav", root / "unlock.wav")
        env = dict(os.environ, ACH_ICONS_DIR=str(icons), CARGO_TARGET_DIR=str(root / "target"))
        for command in (["test", "--lib"], ["build", "--lib", "--release"]):
            subprocess.run(["cargo", *command, "--locked"], cwd=root, env=env, check=True)
        output.mkdir(parents=True)
        shutil.copyfile(root / "target/release/achievements.dll", output / "OceanBayAchievements.dll")
        for name in ("NOTICE", "LICENSE"):
            shutil.copyfile(HERE / name, output / name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    build(args.checkout, args.output)
