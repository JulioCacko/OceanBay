# OceanBay weather benchmark component

Source: https://github.com/Adstar123/VarIable-Weather-Everywhere
Revision: `897d424518080b14be35bad5f55dadbf7fba8804` (0.2.0).
License: GPL-3.0-or-later; see LICENSE and retained source attribution.

OceanBay adds its mapped-image prefix to discovery and a `none` hotkey value.
Disabled hotkeys are not polled. Runtime guards remain intact.
OceanBay also synchronizes the falling-rain input from the held precipitation
preset, following VODKA's GPL-3.0-or-later Rain Fix at
`18b1fcf3b8c035ccab46975557cbe4fde0d71f6b` (kGierek, Enlil, KetcappDev origins).
The input address is resolved from a verified instruction, not a blind write.
Ownership uses compare-and-swap. Missions, loading, dry weather and external
writers release or prevent the override. The measured rain output stays read-only.
The original configuration file is retained because upstream tests compare it with
the embedded defaults. Build with `cargo build --release --locked` in this folder.
Do not install this component globally for benchmarks. Use an isolated copy per run.
