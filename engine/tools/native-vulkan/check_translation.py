"""Check eight local OceanBay shaders per stage with a local PengVIn checkout."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="PengVIn source root")
    parser.add_argument("cache", type=Path, help="OceanBay created-shaders.bin")
    parser.add_argument("--adapter", help="also create compute pipelines on a matching NVIDIA GPU")
    args = parser.parse_args()
    shader = (args.source / "crates" / "pengvin-shader").resolve(strict=True)
    cache = args.cache.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="oceanbay-spirv-") as temp:
        root = Path(temp)
        (root / "src").mkdir()
        (root / "src/main.rs").write_bytes(Path(__file__).with_suffix(".rs").read_bytes())
        (root / "src/compiler.rs").write_bytes(Path(__file__).with_name("compiler.rs").read_bytes())
        (root / "Cargo.toml").write_text(
            '[package]\nname="oceanbay-spirv-check"\nversion="0.1.0"\nedition="2024"\n'
            '[workspace]\n[dependencies]\nash="0.38"\npengvin-shader={path='
            + json.dumps(shader.as_posix(), ensure_ascii=False) + '}\n',
            encoding="utf-8",
        )
        subprocess.run(["cargo", "run", "--", str(cache), *([args.adapter] if args.adapter else [])], cwd=root, check=True)


if __name__ == "__main__":
    main()
