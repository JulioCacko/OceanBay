[README.md](https://github.com/user-attachments/files/35953159/README.md)
<h1 align="center">OceanBay</h1>

<p align="center">Native x86-64 execution · Xbox Series compatibility layer · Direct3D 12 · Windows</p>

<p align="center">
  <img src="https://img.shields.io/badge/preview-0.2.0--pre.1-1aa6a6" alt="Preview 0.2.0-pre.1">
  <img src="https://img.shields.io/badge/platform-Windows%20x64-2b2f33" alt="Windows x64">
  <img src="https://img.shields.io/badge/graphics-Direct3D%2012-ff6f61" alt="Direct3D 12">
  <img src="https://img.shields.io/badge/language-Rust-2b2f33" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-1aa6a6" alt="GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="https://github.com/JulioCacko/OceanBay/releases/tag/v0.2.0-pre.1"><b>⬇ Windows package</b></a> ·
  <a href="https://github.com/JulioCacko/OceanBay/releases/tag/v0.2.0-pre.1">Release notes</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="GLOSSARY.md">Glossary</a> ·
  <a href="https://github.com/JulioCacko/OceanBay/issues">Report a problem</a>
</p>

> **Development preview.** The title boots to its menu and holds 60 FPS there on an RTX 3070, and an earlier build of this tree ran 17 minutes of play at a steady 60 FPS from a carried-over save. The settings menu, the keyboard and mouse controls and the background pipeline making of 0.2.0-pre.1 have had a boot check only. There is no launcher yet.

**OceanBay** runs **Grand Theft Auto VI** for Xbox Series (build 1.0.2.1) on a
Windows PC. The title's own x86-64 code runs on the host CPU, the Xbox system
interfaces it calls are reimplemented, and its Direct3D 12 work is carried to
the PC's Direct3D 12 with its shaders translated. The one build supported is
`game_scarlett_master.exe` 1.0.2.1 (BLAKE3 `b99f876b…`); the executable's hash
is checked before any hook is placed.

> **No game files are included.** You need your own copy of the title. This is
> an unofficial community project, not an official PC release.

## What's new in 0.2.0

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
| Boot and menu | Title menu at 60 FPS for two minutes, RTX 3070, driver 621.47 | Longer sessions on other cards |
| Gameplay | 17 minutes at a steady 60 FPS from a carried-over save, clean exit (build before the menu port) | The same on 0.2.0-pre.1 |
| Pipelines | Background making compiles and passes its tests | First run from an empty cache, in the world |
| Upscaling | DLSS and FSR upscaling; FSR frame generation 2x seen running | DLSS frame generation (needs an RTX 40 or 50 card) |
| Controls | Map, camera and vehicle hooks install; key-cap prompts picked with no pad connected | Play with keyboard and mouse, minigames |
| Achievements | Unlock requests are parsed and stored; one identifier is known of 55 | The other 54 identifiers, seen as they unlock |
| Launcher | None yet | Planned: presets, controls, achievements page, save export and import |

## Download and start

**Published download: [0.2.0-pre.1](https://github.com/JulioCacko/OceanBay/releases/tag/v0.2.0-pre.1).** The zip holds `ocean-bay.exe`, the Direct3D 12 Agility SDK runtime, the shader replacements and the licence files.

1. Extract the whole zip to a writable folder. Keep `ocean-bay.exe`, `D3D12` and `shader-replace` together.
2. Run it against your copy of the title:

```powershell
.\ocean-bay.exe run "C:\Games\Title\game_scarlett_master.exe" --execute -- -skipToIIS
```

3. On a card with 8 GB or less, add `--console series-s`.

The game folder is not changed. Settings, saves, caches and logs live under
`%LOCALAPPDATA%\ocean-bay`, or where `OCEAN_BAY_DATA_DIR` and
`OCEAN_BAY_CACHE_DIR` point.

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

Terms are defined in the [glossary](GLOSSARY.md); the decisions behind this
tree are in [docs/adr](docs/adr).

## Credits and license

[GPL-3.0-or-later](LICENSE). OceanBay is based on GIMZZY larp, and carries
work from the projects named in [CREDITS.txt](CREDITS.txt),
[CREDITS-HOMIE.txt](CREDITS-HOMIE.txt),
[COPYRIGHT-GIMZZY.txt](COPYRIGHT-GIMZZY.txt) and
[THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt); what changed here is in
[CHANGES.txt](CHANGES.txt). README organization follows
[JulioCacko/The-Order-1886_pc](https://github.com/JulioCacko/The-Order-1886_pc).

Grand Theft Auto VI belongs to its rights holders, including Rockstar Games
and Take-Two Interactive. This project is not affiliated with or endorsed by
them, by Microsoft, NVIDIA or AMD. No game executable, game data or player
save is distributed.
