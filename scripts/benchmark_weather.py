"""Stage fixed weather for an isolated OceanBay benchmark; verify runtime observations."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil

REVISION = "897d424518080b14be35bad5f55dadbf7fba8804"
PRESETS = dict(zip(
    ("Sunny", "Clear", "Misty", "Fog", "Clouds", "Overcast", "DarkOvercast",
     "Drizzle", "Shower", "Rain", "Thunder", "Thunderstorm", "TropicalStorm", "Hurricane"),
    (0x614A1F91, 0x36A83D84, 0x5974E8E5, 0xD61BDE01, 0x30FDAF5C, 0xBB898D2D,
     0x19D4F1D9, 0x995C7F44, 0xE72679D5, 0x54A69840, 0xB677829F, 0x7C1C4A13,
     0x06695AA4, 0x320D0951)))
WET = set(list(PRESETS)[7:])


def normalize(value):
    return re.sub(r"[^a-z0-9]", "", value.lower())


def stage(run, dll, preset, plan_name="bench-plan.json"):
    run, dll = Path(run).resolve(), Path(dll).resolve()
    if not dll.is_file():
        raise ValueError("Build VarIableWeather.dll before staging weather")
    plan_path = run / plan_name
    plan = json.loads(plan_path.read_text(encoding="utf-8-sig"))
    if plan.get("format") != "oceanbay-virage-plan" or not plan.get("passes"):
        raise ValueError("Expected a populated OceanBay benchmark plan")
    if not plan.get("route", {}).get("parts"):
        raise ValueError("Use an external route with saved geometry for weather variants")
    if preset not in PRESETS:
        raise ValueError("Unsupported weather preset")
    component = run / "weather-local/OceanBay/mods"
    component.mkdir(parents=True, exist_ok=False)  # Never reuse persistent state from another run.
    target = component / "VarIableWeather.dll"
    shutil.copyfile(dll, target)
    config = (f"[weather]\nenabled = 1\nfair_share = 0\nrain_fix = 1\nforce = {preset}\n"
              "[dev]\ndev = 1\nfast = 0\ntour = 0\n"
              "key_next_weather = none\nkey_storm = none\nkey_new_spell = none\nkey_toggle = none\nkey_status = none\n")
    (component / "VarIableWeather.ini").write_text(config, encoding="utf-8")
    digest = hashlib.sha256(target.read_bytes()).hexdigest()
    recipe = hashlib.sha256(config.encode()).hexdigest()
    route = plan["route"]
    route["name"] += f"-weather-{preset.lower()}-{digest[:12]}-{recipe[:12]}"
    route["variant"] = True
    plan_path.write_text(json.dumps(plan, indent=2), encoding="utf-8")
    settings_path = run / "bench-settings.json"
    settings = json.loads(settings_path.read_text(encoding="utf-8-sig")) if settings_path.exists() else {}
    settings["route"] = route["name"]
    settings_path.write_text(json.dumps(settings, indent=2), encoding="utf-8")
    environment = {"LOCALAPPDATA": str(run / "weather-local"), "OCEANBAY_MODS": "VarIableWeather.dll"}
    for number in range(1, len(plan["passes"]) + 1):
        for suffix in ("FLIGHT_WEATHER", "FLIGHT_WEATHER_AFTER_HALF"):
            environment[f"BENCHMARK_P{number}_{suffix}"] = "0"
    # Apply after BenchVariables; OCEANBAY_LOAD_DLLS retains the scenario hook.
    metadata = dict(format="oceanbay-weather-variant", version=1, preset=preset,
                    requested_hash=PRESETS[preset], upstream_revision=REVISION,
                    dll_sha256=digest, config_sha256=recipe, ranked=False,
                    verification="pending", environment=environment)
    (run / "weather.json").write_text(json.dumps(metadata, indent=2), encoding="utf-8")
    return metadata


def verify(run):
    run = Path(run)
    metadata = json.loads((run / "weather.json").read_text(encoding="utf-8"))
    log = run / "weather-local/OceanBay/mods/VarIableWeather.log"
    lines = log.read_text(encoding="utf-8", errors="replace").splitlines() if log.exists() else []
    observations = [line for line in lines if "status: rain at the camera" in line]
    valid = []
    for line in observations:
        held = re.search(r'holding Some\("([^"]+)"\)', line)
        rain = re.search(r"rain at the camera ([0-9.]+)", line)
        faults = re.search(r"(\d+) faults", line)
        good = (held and normalize(held[1]) == normalize(metadata["preset"])
                and "mission no," in line and "quiet false," in line
                and faults and int(faults[1]) == 0)
        if metadata["preset"] in WET:
            good = good and rain and float(rain[1]) > 0
        valid.append(bool(good))
    # This verifies sampled observations only, not uninterrupted weather across every frame.
    passed = len(valid) >= 2 and all(valid[-2:])
    report = dict(verified=passed, scope="last two runtime status samples",
                  observations=observations, reason=None if passed else
                  "Need two settled, mission-free, fault-free samples; wet presets also require measured rain")
    (run / "weather-verification.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    prepare = commands.add_parser("stage")
    prepare.add_argument("run", type=Path)
    prepare.add_argument("dll", type=Path)
    prepare.add_argument("preset", choices=PRESETS)
    prepare.add_argument("--plan-name", default="bench-plan.json")
    check = commands.add_parser("verify")
    check.add_argument("run", type=Path)
    args = parser.parse_args()
    if args.command == "stage":
        print(json.dumps(stage(args.run, args.dll, args.preset, args.plan_name), indent=2))
    else:
        report = verify(args.run)
        print(json.dumps(report, indent=2))
        raise SystemExit(0 if report["verified"] else 1)


if __name__ == "__main__":
    main()
