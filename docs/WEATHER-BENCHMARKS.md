# Fixed-weather benchmark variants

The experimental automation component uses VarIable Weather Everywhere 0.2.0,
pinned to `897d424518080b14be35bad5f55dadbf7fba8804`. Source and license are
under `third-party/variable-weather-everywhere`. It is not enabled during normal play.

Build and test on Windows x64:

```powershell
cargo test --locked --manifest-path third-party/variable-weather-everywhere/Cargo.toml
cargo build --release --locked --manifest-path third-party/variable-weather-everywhere/Cargo.toml
python -m unittest discover -s scripts -p test_benchmark_weather.py
```

Use the external six-zone route, whose plan retains its geometry. After the
benchmark runner writes its plan and settings and obtains `BenchVariables`,
stage a preset before starting the engine:

```powershell
python scripts/benchmark_weather.py stage $run third-party/variable-weather-everywhere/target/release/VarIableWeather.dll Rain
$weather = Get-Content "$run/weather.json" -Raw | ConvertFrom-Json
foreach ($property in $weather.environment.PSObject.Properties) {
    [Environment]::SetEnvironmentVariable($property.Name, [string]$property.Value, 'Process')
}
```

Apply these variables last. Do not rewrite the plan or settings after staging.
Keep the runner's explicit cache path, graphics file,
save-copy directory and scenario-hook variables. Use a fresh child process and run
directory for every zone and preset. The component uses an isolated LOCALAPPDATA
folder; it never replaces installed mods or reuses another run's weather state.

Available presets: Sunny, Clear, Misty, Fog, Clouds, Overcast, DarkOvercast,
Drizzle, Shower, Rain, Thunder, Thunderstorm, TropicalStorm and Hurricane.
Stage each preset against all six route zones. Geometry and zone order stay intact.
Random spells, weather tours, accelerated time and hotkeys are disabled. The
benchmark hook's two weather writers are disabled so they cannot fight the component.
Diagnostic status logging stays enabled. This adds overhead; compare weather variants
with equally instrumented controls, not uninstrumented release scores.

After the engine exits:

```powershell
python scripts/benchmark_weather.py verify $run
```

Missing logs, active missions, runtime faults, or unsettled weather fail verification.
Wet presets also require measured precipitation at the camera. Two consecutive valid
status samples establish sampled verification only. Inspect the complete log and
capture before accepting an entire measured interval: cloud fronts can take minutes
to reach the camera, and missions intentionally take control of weather.

Weather identity, configuration and component hashes are recorded in `weather.json`.
Every route receives a distinct variant name and remains excluded from standard
ranking. Preserve original saves. Never combine weather variants with the standard
six-zone baseline or claim unobserved conditions as measured results.

OceanBay disables its own weather-release watchdog during benchmark runs. Keep
`BENCHMARK_RUN_DIR` set. Do not enable another weather controller alongside this one.

## Initial runtime validation, 17 December 2026

The subsequent falling-rain correction adds input synchronization from the held
precipitation preset. The input is resolved from a verified instruction and
updated only through ownership-preserving compare-and-swap. Missions, loading,
dry weather and external overrides take priority. The independent rain-at-camera
output remains read-only. A corrected 4K-output Rain probe measured 0.55 and
captured visible falling streaks. The earlier dry Rain result below remains an
accurate record of the failure before this correction.

The initial six-case matrix also exposed a validation failure: port-road completed
its camera flight, but its first quarter lasted 13.90 seconds instead of 12.75.
The result remains rejected as `scenario_mismatch / quarter_duration`. Timing
tolerances remain unchanged. Interrupted trials and retries retain separate folders.

The six-zone 4K matrix uses Sunny on island-road, Rain downtown, Fog on coast,
Thunderstorm on port-road, Overcast at house and Hurricane on fast-drive.
DLSS Quality renders at 2560x1440 into 3840x2160, with frame generation off.
These are six separate weather-and-location cases, not a complete cross-product
of every weather with every location. They cannot isolate weather cost from
location cost or establish three-run release medians.

Two independent downtown runs used copies of the Clancy profile, Series X visuals,
native 2560x1440, no upscaler and no frame generation. Both completed, retained
30 unchanged original save files, and produced 2560x1440 screenshots and
128.2-second videos with FPS and frame-time overlay.

Fog passed sampled runtime verification: the game reported Fog held by this mod,
no mission, no loading state and zero faults. Average real FPS was 23.33, 1% low
11.33 FPS and p99 71.54 ms, with two frames over 100 ms. This fails performance
acceptance and does not replace three-run, six-zone validation.

Rain was held correctly with zero faults, but camera precipitation remained 0.00
through all three status samples. Its weather verification failed. Do not label
its 22.51 FPS diagnostic as a validated rainy-weather benchmark. Wet-weather
compatibility and longer settling remain unresolved; the remaining presets have
not received runtime validation.

Private evidence folders: `<private-evidence-root>/weather-fog/zone-2/` and
`<private-evidence-root>/weather-rain/zone-2/`. Captures remain outside the repository.

## Upscaler status accounting

Investigation of the intermittent Off label found shared activity counters being
reset by diagnostic reports. DLSS, FSR and XeSS now retain cumulative successful
evaluation counts; diagnostic rates use independent previous snapshots. Two
regression tests cover consecutive reports and independent activity readers.
Successful evaluations remain the source of activity. SDK failures remain reported.

The initial completed 4K cases reported DLSS at every sampled benchmark checkpoint,
with 2560x1440 internal rendering into 3840x2160 output and no logged NGX failure.
Checkpoint samples establish observed activity, not continuous per-frame coverage.
The status correction requires its separately recorded native build; earlier
matrix captures retain their original engine identity.
