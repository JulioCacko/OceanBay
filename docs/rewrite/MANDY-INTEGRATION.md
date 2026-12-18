# Mandy 2.1.0 integration: work in progress

This branch implements the approved performance-first integration plan. It is
not a published release or a claim of Mandy's advertised performance gains.
The released 0.3.3 binaries remain the comparison baseline.

## Provenance

The supplied Mandy tree identifies as 2.1.0 and declares GPL-3.0-or-later.
It has no Git metadata. Its 630 Rust/Cargo/C/header/license files have the
sorted-record SHA-256 fingerprint
`737ae072135499e19d7fd4379a2f70b46de403568d2216d9171dd583599883eb`.
The private provenance record retains every input-file hash. CREDITS.md and
adapted source headers preserve project origins.

## First isolated candidate

- Automatic decompressed-result RAM cache: 0/128/256/512 MiB by system RAM,
  512 MiB on the 64 GiB test machine. `OCEANBAY_INFLATE_CACHE_MB=0` disables
  it; a numeric override is bounded to 1024 MiB. File-open generations and
  compressed-content hashes prevent stale reuse. Pressure eviction retains
  in-flight readers and rejects late inserts from the previous pressure epoch.
- Independent plain-zlib disk tier: up to 8 GiB, configurable downward with
  `OCEANBAY_ZLIB_CACHE_GB`; zero disables it. It uses a separate namespace and
  preserves the existing BCPack store. Free-space admission keeps max(10 GiB,
  5% of the volume), rechecks each write batch and accounts for index growth.
  Corrupt or unavailable cache records fall back to original reads.
- NVIDIA constant-float experiments: a normal finite constant removes one
  unnecessary zero comparison from legacy multiplication. A median with two
  normal finite bounds can use two min/max operations instead of five. Zero,
  denormal, infinite and NaN bounds keep the old median path. Existing NVIDIA
  and FTZ gating remains; `OCEANBAY_SHADER_CONSTANT_FLOAT=1` opts into these
  experiments. The switch participates in shader-cache identity.

Focused checks pass: 13 storage/policy tests, 8190 emitted-IR multiply cases,
561 emitted-IR median cases, and DXIL validation/hardware pipeline creation
for two baseline/candidate multiply kernels. Release and diagnostics builds
of the storage integration type-check. These are not full-corpus or gameplay
acceptance results. See [check commands](../../engine/tools/mandy-check/README.md).

## Remaining work

Audio priority retention, additional visual/hash-scoped fixes, complete shader
preparation coverage, isolated and combined gameplay measurements, package
checks and trusted Linux/Proton validation remain open. Do not promote shader
experiments or claim a cache benefit before matched measurements.

Weather evidence must use multiple original gameplay screenshots per preset,
with the FPS/frame-time overlay, actual runtime dimensions and sampled weather
verification. Curated images retain original files and provenance. Screenshots
take priority over video. Weather variants remain separate from the standard
performance baseline; rejected or incomplete runs remain labelled.

Keep the desktop at 4K, preserve Series X visual settings and original saves,
and retain the agreed per-zone regression limits. The 30-real-FPS target may
remain unmet only with actual failures reported. Public publication remains
blocked until the trusted Linux/Proton validation gate passes.
