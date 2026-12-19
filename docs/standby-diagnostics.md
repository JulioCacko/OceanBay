# Spare texture heaps and frame timing

OceanBay prepares spare texture heaps on a background thread. A spare can
avoid an allocation during a frame, but it occupies memory that the scene
may need. This experiment measures that tradeoff on the existing allocator.

## Standby policy

Set `OCEANBAY_STANDBY_GUARD` before starting the engine.

| Value | Effect |
| --- | --- |
| Unset | Observe during frame-file captures and measured sessions. Otherwise off. |
| `off` or `0` | Use the existing allocation policy without comparing decisions. |
| `report` | Compare both decisions and preserve OceanBay's original result. |
| `guard` | Also decline an otherwise approved spare when either headroom check fails. |

The Thanos reference checks standby buffers. OceanBay applies the same
thresholds to the requested texture pool block. Available commit must be at
least 2 GiB. Local usage plus recent growth, the existing reserve, the
requested block and 384 MiB must be strictly below OceanBay's working target.
The physical check includes texture heap growth since the last reading.
When the growth gate runs, its decision also includes other committed growth
and pending reservations. The new block counts once. The target already
includes its own margin. The extra cushion may cost performance, which is why
enforcement requires an explicit choice. The experiment never overrides a
physical or budget refusal and never denies a required allocation.

The background worker checks commit first. When either reading is missing
and the other check passes, it preserves the original decision and records
an unknown result. The existing pressure check can skip a request entirely.
Repeated attempts are separate requests, so multiplying counts by a heap size
would overstate savings.

## Reading captures

The local Windows harness `scripts/short_downtown.ps1` runs one 60-second
route. It reads a private JSON object from
`%LOCALAPPDATA%/OceanBay/checks/downtown-paths.json`. Supply absolute paths
for `source` (profile), `CacheSeed`, `template` (graphics settings directory),
`app` (benchmark package), `desktop` (launcher executable), `game`, `overlay`
(settings file), and trusted local PowerShell helpers `display` and `focus`.
The helpers provide `[OceanBayTestDisplay]::Current()` and window focus via
`-Handle`. The private test installation and helpers are not distributed. Use a fresh run
directory and a verified cache seed for each attempt. The harness checks
the cloned save, compares all cache file names and sizes, and hashes selected
cache files. It checks the original save again after exit. Keep the desktop
at 3840 × 2160 and use the same graphics profile for both sides.
Use `-PreflightOnly` to check the paths without copying any player data,
opening the cache files or starting the engine. This does not test drive
reliability. Preparation checks for a save slot manifest and enough space
to copy the cache. Each run uses its own overlay settings file.

1. For the allocation comparison use `-Reserve default -Detail full` with
   `-Standby report` and then `-Standby guard`. Alternate the order on repeats.
2. For incremental telemetry cost use `-Detail timing` and `-Detail full`
   with identical reserve and standby settings. Both record the presentation
   clock and memory samples. This comparison isolates the extra frame fields.
   Total overhead versus normal gameplay needs a separate external measurement.
3. Collect screenshots separately. Check `report/verification.json` before
   comparing runs. Missing internal dimensions leave native rendering unverified.
   Output resolution alone cannot establish the internal resolution.

Each report includes an offline dashboard, JSON and CSV summaries, and
`frames.csv`. Pillow enables the PNG export. Frame intervals use consecutive
rendered presents on the same swap chain. The first frame has no interval.
The frame table includes the age of the most recent memory sample from the
same flight. Values older than two seconds are omitted. A gap over two
seconds makes new memory captures inconclusive. Memory is sampled
roughly once per second. It cannot identify the cause of an individual hitch.
Expand the intervals over 100 ms below a frame plot to inspect signed VRAM
headroom, sample age, GPU and CPU busy times, and upscaler events. Negative
headroom means sampled local usage exceeded the working budget.

Native 1440p requires a 2560 × 1440 frame setup observation. DLSS requires
1920 × 1080 reconstruction input and 2560 × 1440 output. Both use Series X
settings, full textures and no frame generation. The 4K desktop is separate
from the game output. The verifier checks the flight boundaries, three
checkpoints, a continuous render sequence and coverage within one second of
each end of the flight. A checkpoint cannot prove uninterrupted visual parity.

Full telemetry stores cumulative successful DLSS evaluations, failed
upscaler dispatches and successful native color recoveries at each rendered
present. Reports compute changes between samples. A flat DLSS counter can
reflect scheduling. A dispatch failure or recovery during the sampled
intervals makes the result inconclusive. Timing-only runs omit these
counters. Empty fields indicate missing observations.

In `memory.csv`, `standby_pass_*` and `standby_deny_*` group requests by
the original gate. Suffixes give the second decision. Only `pass_vram` and
`pass_commit` represent additional refusals in guard mode. Counts are
cumulative. Reports subtract the first observed value from the last observed
value separately for loading and the timed route. Partial boundary intervals
are excluded. A missing counter is different from a measured zero.

## Matching screenshots

Timing runs disable both automatic benchmark pictures and shown snapshots.
The verifier requires engine confirmation for new runs. Archived runs with
capture active remain readable as exploratory data and cannot enter a
matched comparison. Use separate, fresh directories and identical options
for the measurement and screenshot replay. Run the harness in separate
Windows PowerShell processes so its environment stays local to each run.

```powershell
$options = @('-NativeDirectory', $native, '-Profile', 'dlss', '-Standby', 'guard', '-Detail', 'full')
powershell.exe -NoProfile -File scripts/short_downtown.ps1 @options -RunDirectory $measurement
if ($LASTEXITCODE -ne 0) { throw 'Check the measurement before replaying' }
powershell.exe -NoProfile -File scripts/short_downtown.ps1 @options -RunDirectory $pictures -ReplayOf $measurement
```

Set `$native` to the packaged engine directory. Set `$measurement` and
`$pictures` to absolute paths. The replay needs Pillow and records 3840 × 2160
JPEGs after drawing the performance panel. It checks the build, GPU, save,
cache evidence, plan and graphics settings against the measurement. Each
picture must match the checkpoint's weather and hour. The harness allows
2 m between checkpoint positions and 250 ms between the measured checkpoint
and the replay's capture request on the route clock. These are diagnostic
tolerances. The engine records the camera position at the checkpoint.
Moving objects and the panel readings can differ in the replay.

Open the replay's `report/index.html` for the gallery. Its charts and
`frames.csv` use only the original measurement. `results.json` records the
image hashes, checkpoint offsets and position differences. Review the
pictures for visible metrics and artifacts before sharing them.

## Comparing three runs per side

From the repository root, supply six distinct capture directories.

```powershell
python scripts/diagnostic_compare.py --baseline a1 a2 a3 --candidate b1 b2 b3 --out comparison
```

The comparison checks the build, settings, save, selected cache hashes,
route, weather and rendering checkpoints. Only one tested factor may change.
The dashboard shows medians and the JSON retains each run. A drop greater
than 5% in average FPS or 1% low fails independently. Smaller losses require
at least 10% lower P99 or 30% fewer intervals over 100 ms, without worsening
either pacing measure. Frame detail must cost strictly less than 1% in both
FPS metrics. A short diagnostic cannot establish a release result.
