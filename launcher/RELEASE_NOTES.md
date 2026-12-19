# OceanBay 0.3.4

[English and Portuguese release notes](../docs/releases/0.3.4.md)

This update adds bounded decoded asset caches, 54 mapped achievement IDs,
GPU recovery diagnostics and an optional texture heap guard. Allow shader
preparation to finish after updating. DirectX 12 remains the default.
Gameplay performance, stability and Linux/Proton remain unverified.

# OceanBay 0.3.3

Windows installer and portable packages, experimental Proton wrapper and
OceanBay-signed stable manifest (sequence 3) accompany this release.
Upscaler activity accounting fixes, isolated weather benchmarks and an opt-in
4 MiB device-copy heap experiment are included. Default copy heaps remain
16 MiB. Stable 30 real FPS and full gameplay/platform acceptance remain unmet.
See [complete release notes](../docs/releases/0.3.3.md) and
[measured diagnostics](../docs/rewrite/BENCHMARKS-033.md).

# OceanBay 0.3.2

OceanBay 0.3.2 combines the earlier OceanBay game-focused layout with the
newer launcher and runtime.

- Public previews use an installed-title placeholder and OceanBay-owned branding.
- The achievement sound supplied by Julio Cacko plays for newly committed
  local unlock batches, using a bounded worker without blocking the game.
  A saved on/off setting applies on the next game launch. Duplicate progress
  and failed writes do not replay the sound.
- Credits name Julio Cacko and OceanBay contributors first, followed by the
  foundation, integrations, benchmark, type and design projects. CREDITS.md
  preserves the full project index and original attribution references.
- Horizontal tabs, a contextual help panel and a persistent Play area return.
- Rounded controls and purple, sunset-pink and warm-orange colors replace
  the inherited angular styling and green accents.
- Mona Sans provides the launcher, installer and overlay typography.
- The approved Baylink OB monogram now identifies the launcher, installer,
  startup window, overlay and executable icons. A complete vector logo kit is included in source.
  Installer intro, progress and success screens use the vector monogram;
  the inherited rotating 3D glyph and green halo are removed.
  Continuous rotation and pointer parallax are removed.
- The launcher reads installed-title artwork locally for private use.
  Game artwork files are read from the player's installed copy.
- Shader preparation, graphics controls, audio, language, diagnostics,
  save migration, mods and signed updates remain accessible.
- New navigation labels and help are translated into nine languages.
- The upstream Discord application ID is removed. Presence is inactive unless
  an OceanBay application ID is configured through OCEANBAY_DISCORD_APP_ID.

The installer, portable ZIP and experimental Proton package are signed
with OceanBay-owned hybrid keys through detached signatures and the stable
update manifest. The installer does not have a Windows Authenticode certificate.

## Known limitations

This is a UI and identity update. Stable 30 rendered FPS at native 1440p
has not been achieved. A prior 0.3.1 Downtown control configured for native
1440p averaged 20.21 FPS with a 10.36 FPS 1% low. That result is not a new
0.3.2 benchmark or a qualifying 4K Lab result. GPU device-removal failures
remain unresolved. Complete update/rollback, one-hour stability,
achievement parity and Linux/Proton gameplay validation remain outstanding.
The achievement gallery and picture/gamerscore notifications are not connected;
54 of 55 reference catalog entries still lack mapped game IDs. Progress and
unlock sound tests do not validate every in-game achievement.

UI screenshots show configuration examples. They do not demonstrate measured
gameplay performance. Game files and player data are not included.

See LICENSE.txt, NOTICE, THIRD_PARTY.md and licenses/ for attribution.
