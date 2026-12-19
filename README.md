<p align="center"><img src="assets/brand/oceanbay-horizontal.png" alt="OceanBay" width="620"></p>

<h1 align="center">OceanBay 0.3.4</h1>

<p align="center">Xbox Series compatibility runtime · Windows x64 · Experimental Proton support</p>

<p align="center">
<a href="https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.4">Download 0.3.4</a> ·
<a href="launcher/RELEASE_NOTES.md">Release notes</a> ·
<a href="https://github.com/JulioCacko/OceanBay/issues">Report a problem</a> ·
<a href="LICENSE">GPL-3.0-or-later</a>
</p>

[**Download Windows Setup**](https://github.com/JulioCacko/OceanBay/releases/download/v0.3.4/OceanBaySetup-0.3.4.exe) · [**Portable ZIP**](https://github.com/JulioCacko/OceanBay/releases/download/v0.3.4/OceanBay-0.3.4-windows-x64-portable.zip) · [**Notas em português**](docs/releases/0.3.4.md#novidades-da-versão-034)

OceanBay runs supported Xbox Series software on a Windows PC. It executes
x86-64 code on the host CPU and translates graphics work for DirectX 12.
This unofficial project includes no game files or player data.

## What's new in 0.3.4

- Bounded RAM and disk caches reuse decoded assets. A new optional memory
  guard checks available space before allocating spare texture heaps.
- The gallery maps 54 service IDs worth 1,000G. The 0G platinum stays separate.
- [Frame diagnostics](docs/standby-diagnostics.md) track upscaler recoveries
  and memory readings around hitches. A separate replay captures screenshots.
- DirectX 12 remains the default. [Experimental Vulkan translation](docs/rendering-modes.md)
  requires a separately staged runtime.

**First launch may rebuild shaders.** Back up saves and let preparation finish.
Read the [full notes in English and Portuguese](docs/releases/0.3.4.md).

**Testing status.** Gameplay and Linux/Proton remain unverified for 0.3.4.
Memory pressure and GPU device removal can still interrupt play. Stable 30
rendered FPS at native 1440p remains a target. [Earlier measurements](docs/rewrite/BENCHMARKS-033.md)
and [fixed-weather tests](docs/WEATHER-BENCHMARKS.md) do not measure this build.

Hi Koko is JCk#1542

## Downloads

Get the packages from the [v0.3.4 release](https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.4).

| File | Purpose |
| --- | --- |
| OceanBaySetup-0.3.4.exe | Windows x64 installer |
| OceanBay-0.3.4-windows-x64-portable.zip | Portable Windows installation |
| OceanBay-0.3.4-linux-proton.zip | Windows runtime with experimental Proton wrapper |
| OceanBay-0.3.4-source.zip | Corresponding source snapshot |
| stable.json and *.sig | OceanBay-signed update manifest and detached package signatures |
| SHA256SUMS.txt | Published asset hashes |

The update channel and package signatures use OceanBay-owned hybrid keys.
The Windows installer has no Authenticode certificate and can show an
unknown-publisher warning. Hashes alone do not authenticate a download.
The [0.3.1 release](https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.1)
remains available.

## Windows setup

Use Windows 10 or 11 x64, a Direct3D 12 GPU supporting the game's graphics
features, and the Microsoft Visual C++ runtime. The installer includes the
redistributable. The measured test PC has 64 GB RAM and an RTX 3070 8 GB.
These measurements do not establish a minimum hardware specification.

1. Run the installer, or extract the complete portable ZIP.
2. For portable use, open **OceanBay/App/OceanBay.exe**.
3. Choose the folder containing your supported game copy.
4. Finish shader preparation, then press **Play**.

Keep all runtime DLLs, shaders and license files together. Back up saves
before upgrading. The portable launcher stores player data in the sibling
**OceanBay/PlayerData** folder. Move the entire OceanBay folder when relocating,
including **App/OceanBay.portable**.

The launcher detects compatible prior profiles and offers manual folder
selection. Choose among multiple differing profiles. Originals remain
preserved. Read the [migration guide](docs/rewrite/MIGRATION.md).

## Launcher

OceanBay combines horizontal tabs, rounded controls, a persistent Play area,
shader preparation, graphics, saves, diagnostics and signed updates.
Public previews use OceanBay-owned branding. Installed-title artwork and private
benchmark captures are excluded from promotional materials.

## Updates and diagnostics

The launcher checks OceanBay's GitHub Releases through the Rust helper and
verifies the signed stable manifest with the compiled OceanBay public key.
Installation requires the player's approval. Recovery and manual rollback
are implemented, with complete end-to-end validation still outstanding.

For an issue, include the package version, GPU, driver, graphics settings,
steps to reproduce and relevant launcher or engine logs. Review logs for
private paths before posting. [Open an issue](https://github.com/JulioCacko/OceanBay/issues).

## Linux / Proton

The experimental Proton package contains the Windows runtime and an
umu-launcher wrapper. Linux gameplay validation remains outstanding.
The WPF launcher requires a working .NET Framework 4.8 environment in
the selected prefix. See [linux/README.md](linux/README.md).

## Build from source

Build on Windows with Rust, Visual Studio C++ Build Tools and the Windows SDK.
The engine toolchain is pinned in engine/rust-toolchain.toml. The engine and
launcher have separate Cargo workspaces.

~~~powershell
Set-Location engine
cargo build --release --locked --bin oceanbay-engine --bin oceanbay-watch
Set-Location ../launcher
cargo build --release --locked
~~~

Outputs are under engine/target/release and launcher/target/release.
A compiled executable alone is insufficient for distribution. Required
runtime DLLs, replacement shaders and licenses must accompany it.
Packaging tools are under launcher/scripts and launcher/installer.

Developer preview mode uses a neutral installed-title placeholder and project-owned
branding. Keep captures containing third-party title names or artwork private.

Some engine unit tests reference missing storage fixtures in the supplied
foundation. A successful release build does not establish full test coverage.

## Project and licenses

OceanBay uses the 0.3.1-test.46 foundation with OceanBay product identity.
Original copyright and trademark notices remain in legal credits. Earlier
installation names remain in migration detection.

See [LICENSE](LICENSE), [NOTICE](NOTICE), [THIRD_PARTY.md](THIRD_PARTY.md)
and the [release status](docs/rewrite/RELEASE-STATUS.md).

[OceanBay logo kit and usage guide](assets/brand/README.md)

## Credits

**Julio Cacko and the OceanBay contributors.**

OceanBay builds on Kelvaroq 0.3.1-test.46, inherited upstream projects,
Clancy frame-generation work and the credited benchmark, components, fonts
and design references. See [the complete project credits](CREDITS.md),
[NOTICE](NOTICE) and [THIRD_PARTY.md](THIRD_PARTY.md).

## Achievement and animation verification

The launcher checks 55 pictures, the 54 service IDs, a separate 0G platinum
and 1,000G total. The sound toggle persists across launches. Full in-game
unlock and animated notification coverage remains unverified.
See the [historical test report](docs/rewrite/ACHIEVEMENTS-ANIMATION-032.md)
and [current catalog provenance](assets/achievements/catalog-source.json).
