"""Check an isolated, already warmed city drive captured in presents.csv."""

import argparse
import csv
import json
from pathlib import Path


def analyze(rows, frame_generation):
    start = previous = last_real = frequency = chain = None
    real = displayed = late = freezes = worst = 0
    for row in rows:
        tick, hz = int(row["qpc_ticks"]), int(row["qpc_hz"])
        if hz <= 0 or tick < 0 or not row["swap_chain"] or row["generated"] not in ("0", "1"):
            raise ValueError("Invalid presentation record")
        generated = row["generated"] == "1"
        if start is None:
            if generated:
                raise ValueError("Start the capture on a rendered frame")
            start, frequency, chain = tick, hz, row["swap_chain"]
        if hz != frequency or chain != row["swap_chain"] or (previous is not None and tick <= previous):
            raise ValueError("Capture must use one swap chain and a continuous increasing clock")
        if generated and not frame_generation:
            raise ValueError("Unexpected generated frame")
        previous = tick
        if not generated:
            if last_real is not None:
                gap = tick - last_real
                worst = max(worst, gap)
                late += gap * 1000 > 40 * hz
                freezes += gap * 1000 > 100 * hz
                real += 1
            last_real = tick
            if tick - start >= 300 * hz:
                break
        displayed += 1
    else:
        raise ValueError("Need five minutes bounded by rendered frames")
    elapsed = last_real - start
    passed = (late * 100 <= real and freezes == 0 and real * frequency >= 30 * elapsed
              and (not frame_generation or displayed * frequency >= 60 * elapsed))
    return dict(duration_s=elapsed / frequency, rendered_intervals=real, generated=displayed-real,
                rendered_fps=real * frequency / elapsed, presented_fps=displayed * frequency / elapsed,
                within_40ms_percent=100 * (real-late) / real, over_100ms=freezes,
                worst_ms=1000 * worst / frequency, passed=passed)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("capture", type=Path)
    parser.add_argument("--frame-generation", action="store_true")
    args = parser.parse_args()
    with args.capture.open(encoding="utf-8-sig", newline="") as stream:
        report = analyze(csv.DictReader(stream), args.frame_generation)
    print(json.dumps(report, indent=2))
    raise SystemExit(0 if report["passed"] else 1)
