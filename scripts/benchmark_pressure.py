"""Align completed benchmark flights with GPU and memory telemetry using QPC."""

import argparse
import csv
import json
import math
from pathlib import Path
from statistics import median

from benchmark_series import ZONES


def seconds(row):
    return int(row["qpc_ticks"]) / int(row["qpc_hz"])


def flights(folder):
    plan = json.loads((folder / "bench-plan.json").read_bytes())["passes"]
    current = start = None
    with (folder / "scenario.jsonl").open(encoding="utf-8-sig") as lines:
        for line in lines:
            if not line.endswith("\n"):
                break
            event = json.loads(line)
            pair = event["event"], event["name"]
            if pair[0] == "pass":
                current = plan[int(pair[1]) - 1]
                start = None
            elif pair == ("phase", "flight"):
                start = seconds(event)
            elif pair == ("finish", "flyover") and start is not None:
                yield current, start, seconds(event)
                start = None


def windows(path, intervals):
    with path.open(encoding="utf-8-sig", newline="") as stream:
        rows = csv.DictReader(stream)
        row = next(rows, None)
        for _, begin, end in intervals:
            selected = []
            while row and seconds(row) < end:
                if seconds(row) >= begin:
                    selected.append(row)
                row = next(rows, None)
            yield selected


def busy_times(rows, name):
    times = [float(row[name]) for row in rows if row[name].strip()]
    if any(not math.isfinite(t) or t < 0 for t in times):
        raise ValueError(f"Invalid timing in {name}")
    return median(times) if times else None, len(rows) - len(times)


def pacing(real):
    hz = int(real[0]["qpc_hz"])
    ticks = [int(row["qpc_ticks"]) for row in real]
    if hz <= 0 or any(int(row["qpc_hz"]) != hz for row in real):
        raise ValueError("Invalid or inconsistent QPC frequency")
    gaps = [(b - a) * 1000 for a, b in zip(ticks, ticks[1:])]
    if not gaps or min(gaps) <= 0:
        raise ValueError("Expected increasing render timestamps")
    within = sum(x <= 40 * hz for x in gaps)
    return dict(present_intervals=len(gaps), present_gaps_within_40ms=within,
                percent_within_40ms=round(100 * within / len(gaps), 3),
                present_gaps_over_100ms=sum(x > 100 * hz for x in gaps),
                worst_present_gap_ms=round(max(gaps) / hz, 3))


def analyze(folder):
    intervals = list(flights(folder))
    memory = windows(folder / "memory.csv", intervals)
    frames = windows(folder / "presents.csv", intervals)
    for (step, _, _), samples, presents in zip(intervals, memory, frames, strict=True):
        real = [r for r in presents if r["generated"] == "0"]
        if not samples or len(real) < 2:
            raise ValueError(f"Missing telemetry for {step}")
        excess = [int(r["card_used_mb"]) - int(r["card_budget_mb"]) for r in samples]
        gpu, missing_gpu = busy_times(real, "gpu_busy_ms")
        cpu, missing_cpu = busy_times(real, "cpu_busy_ms")
        yield dict(zone=ZONES[step["zone"] - 1], warmup=step["warmup"],
                   memory_samples=len(samples), samples_over_budget=sum(x > 0 for x in excess),
                   peak_excess_mb=max(0, max(excess)),
                   peak_shared_mb=max(int(r["shared_used_mb"]) for r in samples),
                   rendered_samples=len(real), missing_gpu_samples=missing_gpu,
                   missing_cpu_samples=missing_cpu, median_gpu_ms=gpu, median_cpu_ms=cpu,
                   **pacing(real))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", type=Path)
    for report in analyze(parser.parse_args().run):
        print(json.dumps(report))
