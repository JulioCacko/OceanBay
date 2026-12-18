# OceanBay 0.3.3 diagnostic results

These measurements describe private test builds preceding the 0.3.3 source
release. They are not measurements of newly distributed binary packages.

Hardware: Ryzen 5 5600X, RTX 3070 8 GiB, 64 GiB RAM. Series X visual defaults,
frame generation off, 60 FPS cap, copied Clancy profile, camera flights and
overlay recording active. Desktop remained 3840×2160 for the NVMe tests.
Game files moved to NVMe; shader cache and recording remained on their previous
drives. Original save files were preserved and checked after each run.

## NVMe, 1440p output

Three interleaved downtown trials were attempted per mode. Values below are
medians of three complete trials. Frames over 100 ms are counts per flight.

| Mode | Internal resolution | Real FPS | 1% low FPS | p99 ms | Frames over 100 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| DLSS custom 75% | 1920×1080 | 17.31 | 9.04 | 93.16 | 9 |
| DLSS Quality | 1706×960 | 18.76 | 8.15 | 96.51 | 10 |
| Native | 2560×1440 | Not accepted | Not accepted | Not accepted | Not accepted |

Native completed only two of three trials. Those completed trials ranged from
3.13 to 23.82 real FPS; the failed trial is preserved separately. There is no
three-run accepted native median. Custom 75% had slightly better median frame
pacing and 1% lows than Quality, while Quality had higher average FPS. Neither
is a proven stable recommendation for the RTX 3070. No global preset changed.

The first custom trial recorded 11.09 FPS and 385.36 ms p99, illustrating the
variation hidden by the median. Video-memory pressure remained severe.

## Previous controls

Earlier 1080p-output controls used DLSS Quality, three runs per zone and a
1080p desktop. Median real FPS / 1% low / p99: downtown 23.91 / 12.16 / 70.30 ms;
house 24.49 / 9.11 / 76.15 ms; fast drive 25.14 / 9.09 / 72.66 ms.
Resolution, desktop state and Windows memory budgets differ from the NVMe
tests. These observations cannot establish a storage-only percentage gain.

The optional 4 MiB device-copy heap experiment recorded downtown medians of
25.13 FPS, 13.71 FPS 1% low and 59.63 ms p99. Reported peak local use changed
by only 10 MB; Windows budgets differed. This does not establish a meaningful
VRAM saving or causal performance gain. The default remains 16 MiB.

Four of six earlier 4K-output weather cases completed. Port-road failed timing
validation twice; fast-drive retry ended with GPU device removal. Those are
not six accepted results. Series S downtown at 4K output recorded 2.09 FPS
and 1012.95 ms p99. Disabling allocation-growth gating did not help and did
not override Windows residency management.

## Evidence and limitations

Original presents, scenario logs, memory samples, provenance, save checks,
screenshots and overlay videos remain private under the benchmark evidence
root. Public promotional material excludes installed-title artwork and game
captures. No generated image is presented as gameplay evidence.

Stable 30 real FPS at native 1440p remains unmet. Five-minute warmed driving,
one-hour stability, all-zone regression checks, complete achievement parity,
update/rollback validation and Linux/Proton package validation remain open.
The tests used explicit shader-precompile-off diagnostics and do not replace
full preparation validation. No Windows VRAM-budget bypass was implemented.
