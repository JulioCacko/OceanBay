# Current gameplay evidence, 17 December 2026

Real gameplay screenshots and video now exist. The six-zone run completed all
six warm-up flights, then ended during the first measured flight. The engine
recorded a window-close request and clean exit code 0. This is an incomplete
benchmark, not a completed acceptance run or an engine crash.

## Build, settings and save provenance

The run used the published 0.3.2 engine, SHA-256
`b1570677aa350f993d790547ee9f24606df6352c93e42020c495b1646bbeb6a8`.
It does not measure the subsequent unreleased achievement or upstream changes.
The game used Series X mode, native 2560x1440, no upscaler and no frame generation.
The old private 4,000 MB streaming override was removed before measurement.

Hardware: Ryzen 5 5600X, RTX 3070 8 GiB, 64 GiB RAM, NVIDIA driver 32.0.16.2147.
Windows Graphics Capture and NVENC recording were active, so capture overhead is
part of these observations. Captured windows are 3840x2160, but game output
is 2560x1440. These are not qualifying PortWatch 4K-output results.

The live Clancy `data/7952987A` folder supplied 30 files to a private test copy.
Source-file hash verification found zero changed originals. The harness drove
benchmark camera routes; this does not prove manual driving behavior.

## Private evidence and diagnostic results


Evidence root: `<private-evidence-root>/published-032-six-zones-02/`.

- `six-zone-window.mp4`: 636 seconds, 10,098 encoded frames, real six-zone warm-up
  footage with OceanBay FPS and frame-time overlay. A decoded preview was checked.
- `warmup-zone-1.jpg` through `warmup-zone-6.jpg`: frames extracted near each
  warm-up midpoint. Alignment is approximate; the visible overlay identifies
  the actual pass. These are warm-up evidence, not acceptance screenshots.
- `presents.csv`, `memory.csv`, `scenario.jsonl`, `bench-plan.json`, `hardware.json`,
  `source-save-verification.json`, and `provenance.json`: original measurement data.
- `results.json`: official benchmark result, status `incomplete`, no zone summary.
- `warmup-diagnostic.json`: separate analysis of complete warm-up flights only.

The diagnostic uses consecutive real-present intervals wholly within each flight.
Generated frames are excluded. The 1% low is the reciprocal mean of the slowest
rounded-up 1% of intervals. The p99 uses nearest rank.

| Warm-up zone | Average real FPS | 1% low FPS | p99 ms | Frames over 100 ms |
| --- | ---: | ---: | ---: | ---: |
| Private capture | 23.73 | 9.99 | 75.92 | 4 |
| Private capture | 16.73 | 3.72 | 156.69 | 21 |
| Private capture | 14.49 | 3.19 | 187.36 | 26 |
| Private capture | 17.69 | 5.87 | 127.65 | 13 |
| Private capture | 14.41 | 4.25 | 185.25 | 27 |
| Private capture | 9.92 | 2.21 | 349.03 | 511 |

These observations do not meet the 30-real-FPS or frame-pacing targets. They also
cannot establish a regression or improvement without matched measured runs.
Logs show severe card-budget pressure: approximately 7.5 GiB local use against
budgets near 5.4–6.0 GiB, with shared-memory use. This remains unresolved.

Additional verified footage remains in
`<private-evidence-root>/current-032-evidence/clancy-street-telemetry.mp4`
(44.93 seconds), with its extracted `clancy-street-video-frame.jpg`.
The earlier `clancy-gameplay-1440p.mp4` is a failed white capture and must not be used.

## Preparation and remaining checks

Early attempts lacked the shared shader cache and game-folder identity. The
subsequent run supplied both, including the sibling `cache/shared` directory.
No shader-ready flag was fabricated. `--prep-essential` allows an already-prepared
Essential set; it does not perform preparation. The native diagnostic used the
explicit Play Now/precompile-off path and cannot replace full preparation checks.
The published package lacked optional VIrage payloads; private testing used the
pinned payload from the original local foundation, with route identity retained.

Open acceptance: three matched measured runs per build and zone, a warmed
five-minute city drive, one-hour stability, native achievement picture/sound
checks, and independent installer, portable and Linux/Proton validation.
New upstream shader changes require fresh preparation and candidate validation.
See [reviewed upstream changes](UPSTREAM-IMPROVEMENTS.md).
