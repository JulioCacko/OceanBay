# Reviewed upstream improvements

These changes are unreleased. They do not establish a performance gain or replace
the six-zone benchmark, frame-pacing, stability, and package acceptance gates.

## Reflection correctness

Source: [larp-more-better](https://github.com/larp-more-better/larp-more-better),
revision `af6892cd7fdbc01c58297fcfe3ffffb17198d8f6`, GPL-3.0-or-later.

The two reflection temporal-resolve shaders assume an 8-entry column suited to
half-resolution rendering. The reviewed fix uses 16 entries per column and three
fill passes, moving cached positions after the 256 cached colors. Shared shader
memory increases from 1,536 to 4,608 bytes for these two exact programs only.
This corrects cache indexing without lowering resolution or visual settings.

Both OceanBay translators contain the same 25 replacement spans, selected by
original code length and FNV hash. Other programs retain their header allocation.
The allocation value participates in the per-program translation key; the source
identity also changes, so existing translations can require preparation again.
No cache-proof marker has been fabricated.

Decoder tests in both crates verify the actual patched instructions, cache
layout, and shared-memory bounds. Retail GPU visual checks remain required.

## Frame-aware background pipeline work

Source: local XEL snapshot `7887e8800818c1918ed29c65a0833c03eaa55628`,
`crates/xel/src/hle/d3d12x/frame_pace.rs`, GPL-3.0-or-later.

Set `OCEANBAY_PSO_AHEAD_MIN_FPS=25` before launching the engine to test the policy.
The default is `0` (disabled) until matched hardware benchmarks show a benefit.
Invalid, non-finite, and negative values disable it.

After the first rendered title frame, a one-second sample below the threshold
pauses new speculative pipeline builds. Three consecutive fast seconds resume
them. Worker polling also detects a window with no rendered frames. Pipelines
requested by the title or already queued for use bypass this gate. Work already
running is not cancelled. Generated frames never count toward this decision.
Monitoring runs independently of overlay visibility and uses nonblocking locks.
OceanBay does not import XEL's optional driver background-cancellation path.

Pure policy tests cover startup, subsecond samples, disabled configuration,
stall detection, slow windows, recovery, and interrupted recovery streaks.

## Integration boundaries and validation

The sources have different pipeline and memory architectures. No wholesale
replacement of memory management, shader defaults, or visual settings was made.
OceanBay already has card-budget, residency, and memory-pressure handling.

Validation completed: four reflection tests across two translator crates, five
pacing-policy tests on Rust 1.98.1, `cargo check -p ocean-bay-gpu`, and the optimized
native engine build (0 errors, 2 warnings). A repeat build compiled no crates,
confirming the binary includes the final source. The warnings report the existing
unused texture-event helper and an unproven translator corpus epoch.
The referenced corpus-proof test is absent from this checkout; its warning is
retained. Matched baseline/candidate gameplay results remain required before
recommending the new pacing switch by default.

Unreleased engine SHA-256:
`32a57bd1ec14d418a255493a871a5983d9f22caa609060339095e10b2f4a48ce`.
The executable is `engine/target/release/oceanbay-engine.exe`; a private test copy
and `validation.json` live under `<private-evidence-root>/`. Published release assets
were not replaced by this candidate.

The two actual reflection containers were also recovered from the private shader
cache, without changing it. Their native lengths and FNV hashes match the two
rules exactly. Both emitted compute shaders pass the Windows SDK DXIL validator.
The standalone pipeline probe now binds per-stage direct constant buffers in
register space 3, matching the runtime. The probe validates and signs DXIL before
passing it to the driver. Both real reflection shaders now validate and create
pipelines on the RTX 3070 with its NVIDIA, maximum-32-lane profile.
Validation failures and empty input now return a failing process status. Negative
tests confirm exit code 1 for empty input and unsupported 64-lane GPU programs.
The default offline profile still needs explicit hardware settings when checking
GPU pipelines: `OCEANBAY_HOST_VENDOR=nvidia`, `OCEANBAY_HOST_MAX_WAVE=32` on this PC.
Private logs and extracted game shaders remain outside the repository in
`<private-evidence-root>/upstream-improvements/`. Do not publish the shader files.
