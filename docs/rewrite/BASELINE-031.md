# OceanBay 0.3.1 Windows reference measurements

Three complete runs on 16 December 2026 used the shipped test.46 engine,
Ryzen 5 5600X, RTX 3070 8 GB, and driver 621.47. The isolated launcher
profile selected Series X, 2560×1440, game scale 1/1, full textures,
100% traffic, pedestrians and distance, uncapped presentation, and no
external upscaler or frame generation. The launcher reported these settings.
Internal render targets still need independent verification.

The archive's 2,288 engine and launcher source files matched the supplied
directories byte for byte. The locked local engine build succeeded with a
pending translator corpus proof and an unused function warning. Its binary
differs from the shipped executable. Use the shipped executable for comparisons.

| Identity | SHA-256 |
| --- | --- |
| Source archive | `7b80d2ed722243aea9332be480cb3a60f32c0ad7e7a5f559e3404706b298fc2a` |
| Shipped reference | `6d8f978e3dd8cd13b0b35d7506f34438096f95b5a3a8ccc81fd5f9a31c0ec402` |
| Local source build | `b8bc4ce5f7fa8179d06480ae5d1d993f90d7724ffd6be3c950f54f48d59a5c15` |

## Results

Each cell shows average rendered FPS / 1% low FPS. Each launch used the
bundled save and six warm-up passes followed by the six measured passes
on the virage-reference route. Calculate each column's median separately.

| Zone | Run 1 | Run 2 | Run 3 | Median |
| --- | ---: | ---: | ---: | ---: |
| Island Road | 26.54 / 15.85 | 15.37 / 3.66 | 26.91 / 15.03 | 26.54 / 15.03 |
| Downtown | 23.74 / 11.09 | 8.42 / 1.70 | 22.76 / 11.14 | 22.76 / 11.09 |
| Coast | 21.59 / 9.87 | 3.43 / 1.40 | 21.74 / 11.33 | 21.59 / 9.87 |
| Port Road | 23.71 / 10.34 | 3.80 / 1.52 | 23.27 / 9.06 | 23.27 / 9.06 |
| House | 22.79 / 10.95 | 3.82 / 1.87 | 21.30 / 8.77 | 21.30 / 8.77 |
| Fast Drive | 21.80 / 7.40 | 3.82 / 1.56 | 21.12 / 7.59 | 21.12 / 7.40 |

Downtown recorded 4, 140 and 2 intervals over 100 ms. Its measured GPU
memory usage exceeded the reported budget in all 179 samples. Peak excess
was 794, 1,055 and 1,012 MB respectively. Run 2 deteriorated across the
route, reaching a median GPU busy time of 304 ms on Coast. Similar peak
excess in runs 2 and 3 makes memory pressure alone an insufficient
explanation. Investigate residency, evictions and transfer stalls under
matched conditions. Retain all three runs even when investigating outliers.

The six-zone suite measures relative throughput. The separate five-minute
city drive, 30/60 pacing, frame generation, visual checks and one-hour
stability gates remain open. See [console comparisons](CONSOLE-REFERENCE.md).

## Candidate A failure on 17 December

The private Windows build with engine SHA-256
`4411d83c5817853c08054d3d394c08c299f817521bc65204f40ecddfab02889f`
completed the six warm-up passes and two measured zones. The engine exited
with DXGI_ERROR_DEVICE_REMOVED (0x887A0005) while preparing Coast on pass
9. The result is a failed run. No candidate median or regression percentage
can be calculated. The underlying cause remains unconfirmed.

| Measured zone | FPS | 1% low | Gaps over 100 ms | Peak over budget |
| --- | ---: | ---: | ---: | ---: |
| Island road | 2.46 | 1.14 | 142 | 1,821 MB |
| Downtown | 1.64 | 0.79 | 92 | 2,219 MB |

All 61 measured Downtown memory samples exceeded budget. Median GPU busy
time was 614.33 ms and median CPU busy time was 18.78 ms. The last sample
before failure reported 8,865 MB used against 6,569 MB budget. These
observations establish pressure but cannot identify the device failure.
See `OceanBay-proof/candidate-031-a/series-05` and the portable profile's
`benchmarks/20261217-031650`. Keep crash dumps private.

The save, camera track, driver and selected graphics settings matched.
**Discard these measurements for performance comparisons.** The engine
rejected the launcher's graphics format. Downtown pipeline samples showed
1920×1080 rendering and 3840×2160 output. Two shorter Downtown diagnostics
repeated that mismatch. The first measured 1.66 FPS and the second failed
the quarter-duration check. Neither tests the requested native profile.
The engine now reads the same graphics format that the launcher writes.
The collector rejects logged graphics failures and conflicting render sizes.
Missing size telemetry still requires separate verification.

The launcher recorded 2 of 55 pipelines prepared for each reference run and
9,996 of 9,996 for the candidate. Both reported ready. The numbers describe
launcher state and do not measure actual live GPU allocations. Repeat the
reference with equivalent preparation before using it for release acceptance.

## Corrected Downtown diagnostic

Engine SHA-256 `2a3578022f55a6dd794b3e404f7b31dcf41ddd80863a6d4de5870616b8676b58`
accepted the launcher's settings. The first attempt stalled before the camera
route began and was stopped. The retry in `benchmarks/20261217-113332`
completed a warm-up and a 60-second measured flight. The engine reported
2560×1440 output, 1/1 scaling, upscaling off and frame generation off.
The telemetry lacks independent internal render dimensions for this path.

Average FPS was 14.46, with an 8.04 FPS 1% low. The 99th percentile frame
time was 110.72 ms. Twelve intervals exceeded 100 ms and the longest was
140.60 ms. Median GPU busy time was 65.36 ms against 12.02 ms on the CPU.
All 59 memory samples exceeded the GPU budget, peaking 1,162 MB over.
The pipeline log recorded zero compilations and zero title waits at session
end. Prioritize GPU residency and time under load in further experiments.
This single flight cannot establish a regression median or the city drive gate.

## Full-detail memory trials on 17 December

The engine can reduce streamed mip detail under sustained pressure even
when the launcher displays full textures. Capture `20261217-114933` logged
that change. Treat the earlier reference medians as historical until both
builds have been retested with fixed detail and matching preparation.

These single Downtown flights used the corrected engine above. Each had
a warm-up and a 60-second measured pass. Set `OCEANBAY_SMALL_PROFILE=0`,
`OCEANBAY_TEXTURE_DETAIL=full` and `OCEANBAY_MEMORY_CENSUS=pools`. Keep
Series X, 2560×1440 output, 1/1 scaling, upscaling off and frame generation
off. Times below are between non-generated presents. Capture IDs omit
the common `20261217-` prefix.

| Capture | Trial | FPS / 1% low | Within 40 ms | Over 100 ms | Peak excess MB | Median GPU ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 115353 | Default buffer limit, 1024 MB | 20.21 / 10.36 | 12.448% | 5 | 984 | 45.34 |
| 115748 | Buffer limit 256 MB | 17.32 / 9.12 | 1.444% | 7 | 1100 | 56.86 |
| 120151 | Physical reserve 1408 MB | 17.71 / 9.72 | 3.010% | 5 | 1108 | 55.12 |
| 120647 | Whole heaps and give-back enabled | 14.91 / 7.50 | 0.447% | 26 | 1141 | 61.98 |

Every sample exceeded the reported local budget. The last pool report
in 120647 showed 237 MB of retained mip textures versus 0 MB in 115353.
The optional whole-heap pass returned before normal eviction could run
on partially occupied heaps. The revised path allows age-based cleanup
above budget and counts pending retirements before choosing more entries.
Keep the experimental switches off by default. These trials do not
establish a release median, visual parity or five-minute driving stability.

### Failed follow-up on the revised engine

Build `99972dc036fb41f20b77dd819169bd779809f051a3d4fc89653ecb274f0d9bf5`
completed shader preparation. Neither measured flight finished. Keep both
failures in the evidence and exclude them from throughput comparisons.

- `121940` enabled whole heaps and give-back. The last pool sample showed
  0 MB of retained mip textures and 6,683 MB allocated on the card.
  The GPU device was lost after the three-quarter checkpoint. Releasing
  the retained cache did not resolve overall pressure.
- `122328` disabled whole heaps, returned give-back to its default and
  enabled D3D12 device removal diagnostics. The device was lost again.
  Every marked pass that began had ended. Six submitted command lists
  had yet to start. The last completed marker was submission 137991 on
  queue 0, frame 31848. This does not identify a failing draw.

Both failures surfaced as `DXGI_ERROR_DEVICE_REMOVED` at a fence read.
The cause is unresolved. The private test installation was restored to
the preceding executable. Preserve the diagnostic build and logs outside
the release package.

## Reproduction

Run `python scripts/benchmark_series.py NEW_DIRECTORY --collect CLI_PATH`
with an isolated profile configured as above. Keep the directory outside
the repository. To check both medians against the 95% threshold in every
zone, run `python scripts/benchmark_series.py CANDIDATE --baseline REFERENCE
--baseline-captures REFERENCE_BENCHMARKS_DIRECTORY`. Use `--captures` for
relocated candidate captures. The script compares launch receipts and
settings. Verify CPU, actual rendering resolution and system load separately. Use
`python scripts/benchmark_pressure.py RUN_DIRECTORY` for flight telemetry.

The original JSONL and settings are under `series-01` in the external
`OceanBay-proof/baseline-test46-031` folder. The raw launcher paths record
the original temporary location. Locate the corresponding captures by
folder name under `profile/Roaming/Kelvaroq/benchmarks` in the same archive.
