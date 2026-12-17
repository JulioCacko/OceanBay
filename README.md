<p align="center"><img src="assets/brand/oceanbay-horizontal.png" alt="OceanBay" width="620"></p>

<h1 align="center">OceanBay 0.3.2</h1>

<p align="center">installed title · Xbox Series compatibility runtime · Windows x64 · Experimental Proton support</p>

<p align="center">
<a href="https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.2">Download 0.3.2</a> ·
<a href="launcher/RELEASE_NOTES.md">Release notes</a> ·
<a href="https://github.com/JulioCacko/OceanBay/issues">Report a problem</a> ·
<a href="LICENSE">GPL-3.0-or-later</a>
</p>

OceanBay runs the supported Xbox Series build of Installed title on a
Windows PC. The title's x86-64 code runs on the host CPU. OceanBay implements
the system interfaces and translates graphics work for Direct3D 12.
This is an unofficial project. Game files and player data are not included.

**Performance work continues.** Version 0.3.2 updates the interface and identity.
Stable 30 rendered FPS at native 1440p remains a target. The prior 0.3.1
Downtown control configured for native 1440p on a Ryzen 5 5600X and
RTX 3070 8 GB averaged **20.21 FPS**, with a **10.36 FPS 1% low**.
This is not a new 0.3.2 measurement or a 4K Lab result. GPU device removal
remains unresolved. Linux/Proton gameplay, one-hour stability, complete
achievement parity and complete update/rollback validation remain outstanding.
See the [benchmark evidence](docs/rewrite/BASELINE-031.md) and
[PortWatch test report](docs/rewrite/PORTWATCH-032.md).

## Downloads

Get the packages from the [v0.3.2 release](https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.2).

| File | Purpose |
| --- | --- |
| OceanBaySetup-0.3.2.exe | Windows x64 installer |
| OceanBay-0.3.2-windows-x64-portable.zip | Portable Windows installation |
| OceanBay-0.3.2-linux-proton.zip | Windows runtime with experimental Proton wrapper |
| OceanBay-0.3.2-source.zip | Corresponding source snapshot |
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

## game-focused launcher

The interface combines earlier OceanBay tabs, softer controls and a persistent
Play area with the newer preparation, graphics, saves, diagnostics and update
features. third-party artwork comes from the installed game's package. Only installed title
appears in these previews.

The images below show configuration examples from 0.3.2. They do not show
measured gameplay FPS or invented playtime.


| Display | Quality |
| --- | --- |

| Controls and sound | Tools and saves |
| --- | --- |

[Light theme](docs/images/0.3.2/launcher-game-light.png) ·
[Advanced settings](docs/images/0.3.2/launcher-advanced.png) ·
[About and licenses](docs/images/0.3.2/launcher-about.png) ·
[Engine preparation UI](docs/images/0.3.2/engine-preparation.png) ·
[Design details and references](docs/rewrite/OCEANBAY-IDENTITY.md)

## Game captures

These unedited images come from the completed 0.3.1 Downtown benchmark.
The test was configured for Series X, native 1440p, full textures and
frame generation off. The benchmark saved reduced-size 1920×1080 JPEGs.
These are not qualifying 4K Lab evidence or new 0.3.2 gameplay tests.

| Downtown, daytime | Downtown, nighttime |
| --- | --- |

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

For single-title developer preview captures, set OCEANBAY_PREVIEW_GAME_DIR to
your installed game folder before using the desktop's --ui-demo mode.
This reads the game's artwork locally.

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

Local progress and the supplied optional unlock sound are implemented. The
achievement gallery, picture notifications and gamerscore presentation remain
incomplete; 54 of 55 reference catalog entries lack mapped game IDs.
See [the test report and screenshots](docs/rewrite/ACHIEVEMENTS-ANIMATION-032.md)
for ledger, migration, sound, motion and asset-audit results. No real player
achievements were changed by the fixture tests.
