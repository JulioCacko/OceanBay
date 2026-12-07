<p align="center"><img src="assets/brand/oceanbay-art.jpg" alt="OceanBay: a city on a bay at sunset" width="100%"></p>

<h1 align="center">OceanBay</h1>

<p align="center">Native x86-64 execution · Xbox Series compatibility layer · Direct3D 12 · Windows</p>

<p align="center">
  <img src="https://img.shields.io/badge/preview-0.2.0--pre.3-fd74af" alt="Preview 0.2.0-pre.3">
  <img src="https://img.shields.io/badge/platform-Windows%20x64-2b2f33" alt="Windows x64">
  <img src="https://img.shields.io/badge/graphics-Direct3D%2012-ff6f61" alt="Direct3D 12">
  <img src="https://img.shields.io/badge/language-Rust-2b2f33" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-1aa6a6" alt="GPL-3.0-or-later"></a>
  <a href="https://fluxer.gg/H7w0Wp5g"><img src="https://img.shields.io/badge/community-Fluxer-7c5cff" alt="Community on Fluxer"></a>
</p>

<p align="center">
  <a href="https://github.com/JulioCacko/OceanBay/releases/tag/v0.2.0-pre.3"><b>⬇ Windows and Linux packages</b></a> ·
  <a href="https://github.com/JulioCacko/OceanBay/releases/tag/v0.2.0-pre.3">Release notes</a> ·
  <a href="https://fluxer.gg/H7w0Wp5g">Community (Fluxer)</a> ·
  <a href="https://github.com/JulioCacko/OceanBay/issues">Report a problem</a>
</p>

> **Development preview.** Started from the launcher on an RTX 3070 (8 GB), the title boots to its menu and holds the 30 FPS cap there. In the world, at the Series X profile and native 2560x1440 with no upscaler and no frame generation, the same card measured about 19 FPS in the flying benchmark over the city: the goal of a steady 30 there is not reached yet. An earlier build of this tree ran 17 minutes of play at a steady 60 FPS with an upscaler. The launcher's save export and import, and the toast's picture, have not been tried in play.

<p align="center"><img src="docs/images/launcher-en-1.png" alt="The launcher's Game page" width="78%"></p>

**OceanBay** runs **Grand Theft Auto VI** for Xbox Series (build 1.0.2.1) on a
Windows PC. The title's own x86-64 code runs on the host CPU, the Xbox system
interfaces it calls are reimplemented, and its Direct3D 12 work is carried to
the PC's Direct3D 12 with its shaders translated. The one build supported is
`game_scarlett_master.exe` 1.0.2.1 (BLAKE3 `b99f876b…`); the executable's hash
is checked before any hook is placed.

> **No game files are included.** You need your own copy of the title. This is
> an unofficial community project, not an official PC release.

## What's new in 0.2.0

- **Upstream v1.2.4 merged in** (0.2.0-pre.3): the Italian menu language,
  several keys for one movement direction, the save slot, audio and loader
  fixes, fewer allocations while streaming. The shader and pipeline caches
  are made again once at the first start.
- **Linux through Proton** (0.2.0-pre.3, not tested by this project): one exe
  for Windows and Proton, upstream's `linux/` scripts, a `-linux.zip` in the
  release. See [Linux (Proton)](#linux-proton).
- **A launcher** (`OceanBay.cmd`), in the look of the menu over the game: pick
  the game folder and the options, press Play. Tabs for the game, display,
  quality, controls, advanced options, tools and achievements; the row under
  the pointer shows its help and its choices on the right. English and
  Brazilian Portuguese.
- **Achievements page**: the 55 with their pictures and descriptions, what is
  unlocked on this PC, and the gamerscore earned. An unlock in the game shows
  a toast with the picture, the name and the description.
- **No wait for pipelines.** The game starts at once. The pipelines earlier
  runs drew with are made in the background, in the order they were first
  needed, and a list of 2,921 of them comes with the layer for a first run.
  Before, the menu was held while some 88,000 were made.
- **Settings menu in nine languages** (F10): English, German, French, Polish,
  Turkish, Simplified and Traditional Chinese, Spanish and Brazilian
  Portuguese.
- **Keyboard and mouse**: controls profiles (Modern PC, Classic PC, custom
  bindings), 1:1 mouse camera, the mouse on the map and menus, keyboard
  driving, and key-cap button prompts.
- **First-person view** (F7 or the menu).
- **Achievements**: the title's unlocks are recorded on this PC, with a toast
  when one is earned.
- **Saves**: shared with the earlier layer's save folder, plus
  `ocean-bay save export`, `import` and `list`.
- **Reflex stays on** while DLSS frame generation is on.

## Status

| Area | Current evidence | Still to prove |
| --- | --- | --- |
| Boot and menu | Started from the launcher: title menu at the 30 FPS cap for two minutes, RTX 3070, no error in the log | Longer sessions on other cards |
| Gameplay | 17 minutes at a steady 60 FPS with an upscaler, from a carried-over save, clean exit (build before the menu port) | The same on 0.2.0-pre.3 |
| Native 1440p | Series X profile, no upscaler, no frame generation, RTX 3070: about 19 FPS in the flying benchmark | 30 FPS in the world (the card's work takes about 37 ms a frame today) |
| Pipelines | Background making compiles and passes its tests | First run from an empty cache, in the world |
| Upscaling | DLSS and FSR upscaling; FSR frame generation 2x seen running | DLSS frame generation (needs an RTX 40 or 50 card) |
| Controls | Map, camera and vehicle hooks install; key-cap prompts picked with no pad connected | Play with keyboard and mouse, minigames |
| Achievements | Unlock requests are parsed and stored, and the launcher's page shows the record; the toast's picture and slide pass their unit tests; one identifier is known of 55 | The other 54 identifiers, seen as they unlock; the toast seen in play |
| Linux (Proton) | The scripts pass `bash -n`; the exe is the Windows one | Any run on Linux |
| Launcher | Opens, writes the settings and starts the game (boot check); every page pictured below | Save export and import; the packaged folder on another PC |

## Download and start

**Published download: [0.2.0-pre.3](https://github.com/JulioCacko/OceanBay/releases/tag/v0.2.0-pre.3)** (the Windows zip, the same with the Linux scripts as `-linux.zip`, and `ocean-bay.exe` alone for a folder that already has the rest). The zip holds the launcher, `bin\ocean-bay.exe`, the Direct3D 12 Agility SDK runtime, the shader replacements, the achievements' table and pictures, and the licence files.

1. Extract the whole zip to a writable folder.
2. Optional: double-click `install-deps.cmd`. It downloads FSR from AMD (and DLSS from NVIDIA on an NVIDIA card) and checks the files. Without them the game's own anti-aliasing is used.
3. Double-click `OceanBay.cmd`. On the **Game** page press **Browse...** and pick the folder of your copy of the title; every dot of the Status panel should turn green.
4. Press **Play**. The first start takes several minutes while the shaders are translated.

The game folder is not changed. Settings, saves, caches and logs live in the
extracted folder (`data`, `cache`, `logs`).

Without the window: `OceanBay.cmd -PlayNow` starts the game at once with the
settings saved last. Without the launcher at all:

```powershell
.\bin\ocean-bay.exe run "C:\Games\Title\game_scarlett_master.exe" --execute --console series-x -- -skipToIIS
```

Run this way, settings, saves, caches and logs live under
`%LOCALAPPDATA%\ocean-bay`, or where `OCEAN_BAY_DATA_DIR` and
`OCEAN_BAY_CACHE_DIR` point. On a card with 8 GB or less, `--console series-s`
asks less of it.

## The launcher

| | |
| --- | --- |
| <img src="docs/images/launcher-en-3.png" alt="Quality page"> | <img src="docs/images/launcher-en-2.png" alt="Display page"> |
| **Quality**: anti-aliasing or upscaler, frame generation, texture detail, streaming budget, with three presets | **Display**: window mode, render resolution, frame rate cap, HDR, exposure |
| <img src="docs/images/launcher-en-7.png" alt="Achievements page"> | <img src="docs/images/launcher-en-6.png" alt="Tools page"> |
| **Achievements**: the 55, their pictures, what is unlocked | **Tools**: logs, a zip for a bug report, save export and import, the shader cache |

What the launcher sets is written into the game's `settings.ini`, so F10 in
the game still changes it. Launcher options are kept in `launcher.ini` beside
it.

**You need**: Windows 10 or 11 x64, a DirectX 12 Ultimate class card (mesh
shaders, ray tracing) with a current driver, and 16 GB of memory or more.

**Optional, not included**: NVIDIA DLSS (`OCEAN_BAY_DLSS_PATH`), AMD FSR
(`OCEAN_BAY_FSR_PATH`) and NVIDIA Streamline (`OCEAN_BAY_STREAMLINE_DIR`), each
a folder with that vendor's DLLs.

## In the game

| Key | What it does |
| --- | --- |
| **F10** | Settings menu: display, controls, upscaling, frame generation, memory, the title's own quality settings |
| **F9** | Performance panel: frame times, memory, pipelines |
| **F7** | First-person view |
| **F8** | Vehicle camera auto-centre: auto, off, on |
| **Alt+Enter** | Borderless fullscreen |

Settings are kept in `settings.ini` and can also be set before a start:

```powershell
.\ocean-bay.exe settings set "C:\Games\Title\game_scarlett_master.exe" upscaler=dlss frame_generation=2x
```

## Graphics and performance

| Option | Values |
| --- | --- |
| Upscaler | Off, DLSS, FSR, DLSS Ray Reconstruction; quality to ultra performance |
| Frame generation | Off, 2x to 6x; by DLSS (through Streamline), FSR or MVFG |
| Ray tracing | Full, reduced (no ray-traced shadows), off |
| Graphics | Default, or ultra (every quality setting at its highest) |
| Texture detail | Full, one or two levels down |
| Frame rate | 30, 40 or 60 |

`OCEAN_BAY_PIPELINE_WAIT=1` holds the menu until every queued pipeline is
made, as before. `OCEAN_BAY_WARM=all` makes every listed pipeline, not only
the used ones.

## Known problems

| Problem | What to do |
| --- | --- |
| Objects missing for a short time on a first run | Their pipelines are still being made; they appear once made. `OCEAN_BAY_PIPELINE_WAIT=1` waits at the menu instead. |
| DLSS frame generation not offered | It needs an RTX 40 or 50 card, a current driver and hardware-accelerated GPU scheduling. FSR and MVFG work on other cards. |
| Device removed, or the game closes | Keep `play.log` and report it with the card, driver and settings. `ocean-bay ziplogs` bundles the logs with the Windows user name removed. |
| Water outlines, distant objects flickering, blocky ray-traced shadows | Known and open. Ray tracing set to reduced avoids the shadow tiles. |
| Sound crackle in long sessions | Reported by players; not yet confirmed fixed. |

## Linux (Proton)

**Not tested by this project.** The `-linux.zip` of a release holds the same
`bin/ocean-bay.exe` as the Windows zip plus upstream's Linux scripts
(`linux/`), which run it under Proton through `umu-launcher`:

```bash
bash linux/setup.sh
bash linux/run.sh /path/to/game/game_scarlett_master.exe
```

What they need, the NVIDIA and AMD notes and how to build on Linux are in
[docs/linux.md](docs/linux.md) (`LINUX.md` in the zip). The Windows launcher
is not used there.

## Building from source

You need the Rust toolchain named in `rust-toolchain.toml` and the Visual
Studio Build Tools (MSVC and the Windows SDK).

```powershell
cargo build --release -p ocean-bay
```

```powershell
cargo test --workspace
```

```powershell
cargo xtask identity
```

```powershell
cargo xtask policy
```

The exe is `target\release\ocean-bay.exe`. Put the Agility SDK's
`D3D12Core.dll` and `d3d12SDKLayers.dll` in `target\release\D3D12`.

## How it works

| Layer | Crate | Role |
| --- | --- | --- |
| Loader | `ocean-bay-loader`, `ocean-bay-pe` | Maps the title's executable, checks its hash, places the hooks |
| System interfaces | `ocean-bay-hle` | Reimplements the Xbox interfaces the title calls: input, audio, storage, users, saves |
| Graphics | `ocean-bay-gpu` | Carries the title's Direct3D 12 work to the host's, with upscaling, frame generation and the overlays |
| Shaders | `ocean-bay-shader`, `ocean-bay-pipeline` | Translates the title's shaders and makes its pipelines |
| Title knowledge | `ocean-bay-game` | Addresses, settings and lists that hold for build 1.0.2.1 |
| Program | `apps/ocean-bay` | The command line: `run`, `precompile`, `save`, `settings`, `ziplogs` |

## Credits and license

[GPL-3.0-or-later](LICENSE). OceanBay is based on GIMZZY larp, and carries
work from the projects named in [CREDITS.txt](CREDITS.txt),
[CREDITS-HOMIE.txt](CREDITS-HOMIE.txt),
[COPYRIGHT-GIMZZY.txt](COPYRIGHT-GIMZZY.txt) and
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt); what changed here is in
[CHANGES.txt](CHANGES.txt). The launcher, the packager and the dependency
fetcher come from Clancy (ka1qux, GPL-3.0-or-later). README organization follows
[JulioCacko/The-Order-1886_pc](https://github.com/JulioCacko/The-Order-1886_pc).

Grand Theft Auto VI belongs to its rights holders, including Rockstar Games
and Take-Two Interactive. This project is not affiliated with or endorsed by
them, by Microsoft, NVIDIA or AMD. No game executable, game data or player
save is distributed.
