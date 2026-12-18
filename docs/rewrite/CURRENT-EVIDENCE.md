# Current gameplay evidence, 17 December 2026

## Latest unreleased candidate measurements

Subsequent 1080q-60 controls completed three runs each for downtown, house and
fast drive. Series X defaults, DLSS Quality (1280x720 internal to 1920x1080
output), 60 FPS cap, no frame generation, no weather DLL and capture active:

| Zone | Median real FPS | Median 1% low FPS | Median p99 ms |
| --- | ---: | ---: | ---: |
| Downtown | 23.91 | 12.16 | 70.30 |
| House | 24.49 | 9.11 | 76.15 |
| Fast drive | 25.14 | 9.09 | 72.66 |

These controls fail the performance target. They match the output/render size
and cap reported by VODKA v0.7.7, but do not establish a direct comparison:
harness revision, exact routes, save, settings seed, capture and PGO conditions
differ or remain unverified. Evidence: `<private-evidence-root>/reference-1080q60/`.

An opt-in 4 MiB device-copy heap experiment completed three downtown runs.
Median real FPS was 25.13, 1% low 13.71 and p99 59.63 ms. Median reported peak
local memory was 6812 MB, versus 6822 MB for the default controls. Windows
budgets differed (6998 versus 6911 MB at those peaks), so these sequential
trials do not isolate a causal improvement or establish meaningful memory
savings. Default device-copy heap size remains 16 MiB; system heaps remain
16 MiB in both modes. The experiment does not change resource retirement,
reuse slots or override Windows residency. Evidence:
`<private-evidence-root>/copy-heap-4m/`.

At 4K output, four of six fixed-weather Series X cases completed with sampled
weather verification. Port-road failed canonical timing validation twice.
Fast-drive was initially stopped by the operator; its retry ended with
`DXGI_ERROR_DEVICE_REMOVED`. All attempts are preserved, including rejected
results. Series S downtown recorded 2.09 real FPS and 1012.95 ms p99 at the
same 4K/DLSS Quality resolution. A separate allocation-growth-guard-off trial
failed timing validation and recorded only diagnostic values (1.27 FPS,
1722.06 ms p99); its physical margin remained enabled. No Windows budget
override occurred. Evidence: `<private-evidence-root>/weather-4k-final/REPORT.md`.

All completed control and experimental runs verified the 30 original save
files unchanged. Full release gates remain open. These diagnostics use the
explicit precompile-off path and do not replace full preparation validation.

The subsequent candidate completed all six measured zones in separate processes,
using the copied Clancy profile, native 2560x1440, Series X defaults, no upscaler
and no frame generation. Capture was active. These are one run per zone, not the
required three-run medians. Candidate engine SHA-256:
`32a57bd1ec14d418a255493a871a5983d9f22caa609060339095e10b2f4a48ce`.

| Zone | Average real FPS | 1% low FPS | p99 ms | Frames over 100 ms |
| --- | ---: | ---: | ---: | ---: |
| Island road | 19.81 | 8.35 | 107.93 | 33 |
| Downtown | 10.31 | 5.49 | 166.58 | 416 |
| Coast | 18.00 | 10.64 | 76.28 | 4 |
| Port road | 9.10 | 4.19 | 231.15 | 433 |
| House | 23.89 | 8.58 | 66.50 | 3 |
| Fast drive | 11.53 | 2.61 | 364.93 | 309 |

All six fail the performance and frame-pacing targets. Each zone has a real
2560x1440 screenshot, video, frame timings and original-save hash verification
under `<private-evidence-root>/candidate-six-independent/zone-N/`.
All 30 original save files remained unchanged in every run.

A separate downtown control disabled unused frame-generation compatibility shims
and supplied the normal SDK path. It recorded 23.25 real FPS, 12.70 FPS 1% low,
66.91 ms p99 and one frame over 100 ms. This single control is not a causal proof
or a release acceptance result. Wallpaper Engine was already absent; it was not
stopped or restarted. Evidence: `<private-evidence-root>/native-1440-clean-sdk/zone-2/`.

A verified DLSS Quality 4K-output downtown run used 2560x1440 internal rendering,
3840x2160 output and no frame generation. It recorded 1.80 real FPS, 0.91 FPS
1% low, 1064.72 ms p99 and 103 frames over 100 ms. Video-memory use peaked near
9469 MB against a 6945 MB budget. It fails the target. Evidence:
`<private-evidence-root>/candidate-4k-quality-fixed/zone-2/`. An earlier attempt
fell back to upscaling off and is not DLSS evidence.

Fixed-weather variants are experimental and excluded from the standard baseline.
See [weather benchmark procedure](../WEATHER-BENCHMARKS.md). Runtime verification
must confirm the requested weather and actual precipitation for wet presets.

## Earlier published-build diagnostic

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
