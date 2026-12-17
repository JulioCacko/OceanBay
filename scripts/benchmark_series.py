"""Collect or compare three independent all-zone CLI benchmarks."""

import argparse
import json
import math
import os
import re
import statistics
import subprocess
from decimal import Decimal
from pathlib import Path


ZONES = ("island-road", "downtown", "coast", "port-road", "house", "fast-drive")
METRICS = ("fps", "low1")
REQUIRED = dict(resolution="2560x1440", scaling_mode="1/1", upscaler="off",
                frame_generation="off", texture_detail="full", frame_rate="unlocked",
                traffic_density="100%", crowd_density="100%", draw_distance="100%")


def result(path):
    events = [json.loads(line) for line in path.read_text(encoding="utf-8-sig").splitlines() if line.strip()]
    if not events or any(e.get("event") == "error" for e in events):
        raise ValueError(f"{path}: missing or failed benchmark")
    run = events[-1]
    if (run.get("event") != "result" or run.get("command") != "bench"
            or run.get("status") != "complete" or run.get("console") != "series-x"
            or run.get("warmup_pass") is not True or not run.get("folder")
            or run.get("route") != "virage-reference"):
        raise ValueError(f"{path}: incomplete or unexpected benchmark")
    zones = run["zones"]
    if [z["zone"] for z in zones] != list(range(1, 7)) or tuple(z["part"] for z in zones) != ZONES:
        raise ValueError(f"{path}: missing or unexpected zones")
    for zone in zones:
        for key in (*METRICS, "samples"):
            value = zone[key]
            if type(value) not in (float, int) or not math.isfinite(value) or value <= 0:
                raise ValueError(f"{path}: invalid {key} in {zone['part']}")
    return run


def summarize(folder):
    runs = [result(folder / f"run-{i}.jsonl") for i in range(1, 4)]
    if len({r["folder"] for r in runs}) != 3 or len({r["route"] for r in runs}) != 1:
        raise ValueError("Need three distinct runs of the same route")
    return {name: {k: statistics.median(r["zones"][i][k] for r in runs)
                   for k in METRICS} for i, name in enumerate(ZONES)}


def regressions(baseline, candidate):
    return [f"{name}.{key}" for name in ZONES for key in METRICS
            if Decimal(str(candidate[name][key])) < Decimal(str(baseline[name][key])) * Decimal("0.95")]


def verified_settings(folder):
    settings = [json.loads((folder / f"settings-{i}.json").read_bytes())["settings"]
                for i in range(1, 4)]
    if any(item != settings[0] for item in settings):
        raise ValueError("Settings changed between runs")
    if any(settings[0].get(key) != value for key, value in REQUIRED.items()):
        raise ValueError("Series does not match the native 1440p profile")
    return settings[0]


def verify_capture(path):
    confirmed = False
    with (path / "session.log").open(encoding="utf-8-sig", errors="replace") as log:
        for line in log:
            if "graphics:" in line and "not applied:" in line:
                raise ValueError(f"{path}: engine rejected graphics settings")
            if "small configuration profile: streamed textures at step" in line:
                raise ValueError(f"{path}: automatic texture reduction active")
            if "settings.ini:" in line and "options set:" in line:
                applied = dict(re.findall(r"(\w+)=([^,;\s]+)", line.split("options set:", 1)[1]))
                for key in ("resolution", "scaling_mode", "upscaler", "frame_generation", "texture_detail"):
                    if applied.get(key) != REQUIRED[key]:
                        raise ValueError(f"{path}: engine did not confirm {key}={REQUIRED[key]}")
                confirmed = True
    if not confirmed:
        raise ValueError(f"{path}: missing engine settings receipt")
    seen = False
    with (path / "pipelines.jsonl").open(encoding="utf-8-sig") as lines:
        for line in lines:
            event = json.loads(line)
            if not event.get("zone"):
                continue
            seen = True
            # DLSS supplies sizes only while active. Missing sizes cannot prove native rendering.
            if "render" in event and (event["render"] != [2560, 1440]
                                      or event.get("output") != [2560, 1440]
                                      or event.get("render_moved")):
                raise ValueError(f"{path}: unexpected render or output dimensions")
    if not seen:
        raise ValueError(f"{path}: missing pipeline telemetry")


def conditions(folder, captures=None):
    """Compare actual launch receipts, including captures relocated after a run."""
    common = None
    for i in range(1, 4):
        path = Path(result(folder / f"run-{i}.jsonl")["folder"])
        if captures is not None:
            path = captures / path.name
        verify_capture(path)
        settings = json.loads((path / "bench-settings.json").read_bytes())
        plan = json.loads((path / "bench-plan.json").read_bytes())
        keys = ("gpu", "gpu_driver", "save_sha256", "console", "resolution", "upscaler",
                "frame_generation", "ray_tracing", "reflex", "frame_rate_cap", "shaders",
                "pipelines_total", "pipelines_prepared", "pipelines_waiting")
        current = {key: settings[key] for key in keys}
        current.update({key: plan["route"][key] for key in ("virage_commit", "track_sha256")})
        if any(value is None or value == "" for value in current.values()):
            raise ValueError(f"{path}: missing launch conditions")
        if common is not None and common != current:
            raise ValueError(f"{path}: launch conditions changed between runs")
        common = current
    return common


def compare_conditions(reference, candidate):
    changed = [key for key in reference if reference[key] != candidate[key]]
    if changed:
        raise ValueError(f"Unmatched benchmark conditions: {', '.join(changed)}")


def collect(cli, folder, game):
    folder.mkdir(parents=True, exist_ok=False)
    # Both release families can silently reduce distant mip detail under load.
    prefix = cli.stem.removesuffix("-cli").upper()
    env = os.environ.copy()
    env[prefix + "_SMALL_PROFILE"] = "0"
    env[prefix + "_TEXTURE_DETAIL"] = "full"
    for i in range(1, 4):
        raw = subprocess.check_output([cli, "settings", "get", game, "--json"])
        (folder / f"settings-{i}.json").write_bytes(raw)
        settings = json.loads(raw)["settings"]
        wrong = [key for key, value in REQUIRED.items() if settings.get(key) != value]
        if wrong:
            raise ValueError(f"Unexpected settings: {wrong}")
        if i == 1:
            initial = settings
        elif settings != initial:
            raise ValueError("Settings changed between runs")
        path = folder / f"run-{i}.jsonl"
        with path.open("xb") as out, path.with_suffix(".stderr").open("xb") as err:
            subprocess.run([cli, "bench", game, "--console", "series-x", "--zones", "all",
                            "--warm", "--json"], stdout=out, stderr=err, check=True, env=env)
        verify_capture(Path(result(path)["folder"]))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--game", default="1")
    parser.add_argument("--collect", type=Path, metavar="CLI")
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--baseline-captures", type=Path, help="Relocated reference benchmarks directory")
    parser.add_argument("--captures", type=Path, help="Relocated candidate benchmarks directory")
    args = parser.parse_args()
    if args.collect:
        collect(args.collect.resolve(), args.folder, args.game)
    values = summarize(args.folder)
    print(json.dumps(values, indent=2))
    if args.baseline:
        if args.baseline.samefile(args.folder):
            raise ValueError("A candidate cannot serve as its own baseline")
        if verified_settings(args.baseline) != verified_settings(args.folder):
            raise ValueError("Baseline and candidate settings differ")
        compare_conditions(conditions(args.baseline, args.baseline_captures),
                           conditions(args.folder, args.captures))
        failed = regressions(summarize(args.baseline), values)
        if failed:
            raise SystemExit(f"Regression above 5%: {failed}")
