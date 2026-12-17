<p align="center"><img src="assets/brand/oceanbay-art.jpg" alt="OceanBay sunset over a bay" width="100%"></p>

<h1 align="center">OceanBay 0.3.1</h1>

<p align="center">Xbox Series compatibility runtime · Windows x64 · Direct3D 12 · Experimental Proton support</p>

<p align="center">
<a href="https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.1">Download 0.3.1</a> ·
<a href="launcher/RELEASE_NOTES.md">Release notes</a> ·
<a href="https://github.com/JulioCacko/OceanBay/issues">Report a problem</a> ·
<a href="LICENSE">GPL-3.0-or-later</a>
</p>

OceanBay runs the supported Xbox Series build of Installed title on a Windows
PC. The title's x86-64 code runs on the host CPU. OceanBay implements the system
interfaces and translates graphics work for Direct3D 12. This is an unofficial
project. Game files and player data are not included.

**Current release status.** Version 0.3.1 is published as stable at the owner's
request. Performance and stability work continues. Stable 30 rendered FPS at
native 1440p has not been achieved. The completed full-detail Downtown control
on a Ryzen 5 5600X and RTX 3070 8 GB averaged **20.21 FPS**, with a **10.36 FPS
1% low**. GPU device removal remains unresolved. Linux/Proton, one-hour stability,
complete achievement parity and complete update/rollback validation remain
unverified. See the [measurements and failed trials](docs/rewrite/BASELINE-031.md).

## Downloads

Download from the [v0.3.1 release](https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.1).

| File | Purpose |
| --- | --- |
| OceanBaySetup-0.3.1.exe | Windows x64 installer |
| OceanBay-0.3.1-windows-x64-portable.zip | Portable Windows installation |
| OceanBay-0.3.1-linux-proton.zip | Windows runtime with the experimental Proton launcher wrapper |
| OceanBay-0.3.1-source.zip | Source snapshot for this release |
| stable.json and *.sig | OceanBay-signed update manifest and detached package signatures |
| SHA256SUMS.txt | Published asset hashes |

The packages and update manifest use OceanBay-owned hybrid signing keys.
The Windows installer has no Authenticode certificate and can show an
unknown-publisher warning. Hashes alone do not authenticate a download.

## Windows setup

Use Windows 10 or 11 x64, a Direct3D 12 GPU supporting the title's graphics
features, and the required Microsoft Visual C++ runtime. The installer includes
the redistributable. The measured test PC has 64 GB RAM and an RTX 3070 8 GB.
These measurements do not establish a minimum hardware specification.

1. Run the installer, or extract the complete portable ZIP.
2. For portable use, open **OceanBay/App/OceanBay.exe**.
3. Add the folder containing your supported game copy through the launcher.
4. Let shader preparation finish, then press **Play**.

Keep the complete package together, including its native runtime and shader
files. Back up saves before upgrading. The portable launcher keeps player data
in the sibling **OceanBay/PlayerData** folder. Move the entire OceanBay folder
when relocating. Preserve **App/OceanBay.portable**.

The launcher detects compatible previous profiles and supports manual folder
selection. Multiple differing profiles require a selection. Originals remain
preserved. Read the [migration guide](docs/rewrite/MIGRATION.md) before importing.

## Game screenshots

These unedited 1920×1080 captures show the Downtown benchmark running in
OceanBay on 17 December 2026. The run used the released engine, Series X
settings, native 1440p output, full textures and frame generation off.
The benchmark saves reduced-size JPEG images. These are not 4K evidence
captures and do not establish gameplay stability.

| Downtown, daytime | Downtown, nighttime |
| --- | --- |

## Launcher screenshots

These screenshots were captured from the released 0.3.1 executable using its
built-in demo mode. Fictional games, activity, hardware examples and counts are
sample data. They demonstrate the interface and OceanBay branding.


| Game details | Graphics settings |
| --- | --- |

| General settings | About and licenses |
| --- | --- |

## Updates and diagnostics

The launcher checks OceanBay's GitHub Releases through the Rust helper and
verifies the signed stable manifest with the compiled OceanBay public key.
Installation requires the player's approval. Recovery and manual rollback are
implemented, with complete end-to-end validation still outstanding.

For a problem report, include the package version, GPU, driver, graphics settings,
reproduction steps and relevant launcher or engine logs. Review logs for private
paths before posting them. [Open an issue](https://github.com/JulioCacko/OceanBay/issues).

## Linux / Proton

The [Linux package](https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.1)
contains the Windows runtime and a wrapper for umu-launcher. This release has
not passed Linux gameplay validation. The WPF launcher requires a working
.NET Framework 4.8 environment inside the prefix.

See [linux/README.md](linux/README.md) for prerequisites and the launch command.

## Build from source

The repository has separate engine and launcher Cargo workspaces. Build on
Windows with Rust and the Visual Studio C++ Build Tools and Windows SDK.
The engine toolchain is pinned in engine/rust-toolchain.toml.

~~~powershell
Set-Location engine
cargo build --release --locked --bin oceanbay-engine
Set-Location ../launcher
cargo build --release --locked
~~~

Outputs are under engine/target/release and launcher/target/release. A compiled
executable alone is insufficient for a distribution. Runtime DLLs, replacement
shaders and license files must accompany it. Packaging scripts are under
launcher/scripts and launcher/installer.

Some engine unit tests reference missing storage fixtures in the supplied
foundation. Do not interpret a successful release build as complete test coverage.

## Project and licenses

OceanBay 0.3.1 uses the 0.3.1-test.46 foundation with OceanBay identity and product
names. The launcher, installer and overlay use OceanBay branding. Earlier
installation names remain where migration compatibility requires them.
Original copyright and trademark notices remain in the legal credits.

See [LICENSE](LICENSE), [NOTICE](NOTICE) and [THIRD_PARTY.md](THIRD_PARTY.md).
The [release status](docs/rewrite/RELEASE-STATUS.md) records outstanding work.
