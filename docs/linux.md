# Running OceanBay on Linux (Proton / Wine)

> **Not tested by this project.** The scripts in `linux/` and the changes for Proton come from
> upstream's Linux branch (v1.2.4-linux, commit 4674906), renamed and merged here. They build and
> the scripts pass `bash -n`; nobody on this project has run them on Linux. A release's
> `-linux.zip` holds the same `bin/ocean-bay.exe` as the Windows zip plus `linux/`: skip step 1
> of the quickstart with it.

`ocean-bay.exe` compiles on Linux as a Windows `x86_64-pc-windows-msvc` binary via `cargo-xwin`, then runs through `umu-launcher` and Steam Proton (`vkd3d-proton`).

## Proprietary and Copyrighted Files

This repository contains **zero** game files, Windows system DLLs, MSVC/Windows SDK redistributables, or GPU vendor binaries. You must supply your own:

- **Game files**: your own Xbox Series title directory (for example, `game_scarlett_master.exe` and its archives).
- **Proton**: installed locally through Steam (`Proton - Experimental` recommended).
- **Windows cross-compilation SDK**: downloaded locally at build time by `cargo-xwin` into your user cache (never committed to the repo).
- **Native `d3dcompiler_47.dll`**: fetched locally into your Proton prefix at setup time via `winetricks` (`linux/setup.sh`). If winetricks installs the known 2013 version, setup upgrades its 64-bit DLL from Microsoft's Windows SDK because it cannot compile shader model 5.1.
- **Optional NVIDIA DLSS / AMD FSR DLLs**: `nvngx_dlssg.dll` / `nvngx_dlssd.dll` come from your installed NVIDIA driver's Wine directory, while `nvngx_dlss.dll` (or AMD FidelityFX DLLs) must be supplied from your own game or SDK copy.

Runtime caches, saves, logs, and the Proton prefix are always kept outside the repository because of `.ocean-bay-root` (`~/.local/share/ocean-bay` and `~/.cache/ocean-bay` by default, or `OCEAN_BAY_HOME` if configured).

---

## Requirements

### Nix / NixOS (`devenv`, `direnv`, or `nix develop`)

The included [devenv.nix](../devenv.nix), [devenv.yaml](../devenv.yaml), [.envrc](../.envrc), and [flake.nix](../flake.nix) provide every non-Rust build and runtime dependency (`cargo-xwin`, unwrapped `clang-cl`, `lld-link`, `dxc`, `umu-run`, `winetricks`, `cabextract`, `shellcheck`). You only need `rustup` with the toolchain from [rust-toolchain.toml](../rust-toolchain.toml) and `x86_64-pc-windows-msvc`:

```bash
rustup toolchain install 1.98.1 --profile minimal --target x86_64-pc-windows-msvc
```

Choose whichever workflow you prefer:

- **`devenv`**: run `devenv shell` in the repository root, or invoke the bundled commands (`ocean-bay-build`, `ocean-bay-setup`, `ocean-bay-run`, `ocean-bay-check`).
- **`direnv`**: run `direnv allow` once so entering the repository directory loads `devenv` automatically (falling back to `use flake` when `devenv` is not installed).
- **`nix develop` / scripts directly**: the scripts under `linux/` automatically enter `nix develop` when `nix` is installed, the checkout has a `flake.nix` and any tool is missing (set `OCEAN_BAY_NO_NIX_AUTO=1` to disable). They keep a copy of `flake.nix` and `flake.lock` in `nix-flake/<hash>/` under the cache directory (`OCEAN_BAY_LINUX_CACHE`; by default `~/.cache/ocean-bay`, or `$OCEAN_BAY_HOME/cache` when `OCEAN_BAY_HOME` is set) and start the shell from that copy.

### Arch / Fedora / Debian & Ubuntu

Install the cross-compile and Proton runtime dependencies with your package manager:

- **Arch Linux**: `pacman -S clang lld llvm cargo-xwin directx-shader-compiler umu-launcher winetricks cabextract`
- **Fedora**: `dnf install clang lld llvm cargo-xwin directx-shader-compiler umu-launcher winetricks cabextract`
- **Debian / Ubuntu**: install `clang`, `lld`, `llvm`, `winetricks`, `cabextract`, `umu-launcher` (or Steam runtime), `cargo install cargo-xwin`, and `dxc` from the DirectXShaderCompiler releases.
- **All distros**: install the pinned Rust target via `rustup toolchain install 1.98.1 --profile minimal --target x86_64-pc-windows-msvc`.

Install **Proton - Experimental** through Steam (or set `PROTONPATH=/path/to/proton`). On X11/Wayland multi-GPU systems (e.g., Intel/AMD iGPU + discrete NVIDIA), ensure Vulkan ICDs are installed for your discrete GPU.

---

## Quickstart

1. **Cross-compile `ocean-bay.exe` and replacement DXIL shaders:**

   ```bash
   ./linux/build.sh --install-toolchain
   ```

   Pass `--diag` for diagnostics builds or `--tracy` for Tracy builds.

2. **Prepare runtime directories, Proton prefix, native `d3dcompiler_47.dll`, and NVIDIA DLSS links:**

   ```bash
   ./linux/setup.sh
   ```

   If using NVIDIA DLSS upscaling, pass `--dlss-dir /path/to/folder/with/nvngx_dlss.dll` (or copy `nvngx_dlss.dll` into `~/.local/share/ocean-bay/dlss/`). Run `./linux/setup.sh --check` at any time for a read-only status summary.

3. **Launch the title:**

   ```bash
   ./linux/run.sh /path/to/game/game_scarlett_master.exe
   ```

   Full output is written to `play.log` inside your data directory and streamed to the terminal (`--no-tail` disables streaming; `--dry-run` skips `--execute`).

---

## Persistent Configuration (`~/.config/ocean-bay/linux.env`)

Copy [linux/config.example.env](../linux/config.example.env) to `~/.config/ocean-bay/linux.env` to store your local game path, custom data directory (`OCEAN_BAY_HOME`), Proton path, or preferred `OCEAN_BAY_*` defaults without modifying tracked files:

```bash
mkdir -p ~/.config/ocean-bay
cp linux/config.example.env ~/.config/ocean-bay/linux.env
```

Once configured, you can start the game simply with:

```bash
./linux/run.sh
```

`linux/run.sh` automatically exposes non-standard directories (and any resolved symlink targets, such as external DLSS DLLs) to Proton's `steamrt4` container via `PRESSURE_VESSEL_FILESYSTEMS_RW`.

---

## GPU & Driver Notes

### NVIDIA

- Enables `PROTON_FORCE_NVAPI=1`, `VKD3D_FILTER_DEVICE_NAME=NVIDIA`, `DXVK_FILTER_DEVICE_NAME=NVIDIA`, and persistent NVIDIA GL/Vulkan shader caches outside the repo.
- Enables `OCEAN_BAY_UPSCALER=dlss`, `OCEAN_BAY_UPSCALER_SCALE=balanced`, and `OCEAN_BAY_REFLEX=boost` when `nvngx_dlss.dll` is present, plus `OCEAN_BAY_FRAME_GENERATION=2x` (`OCEAN_BAY_FRAME_GENERATOR=dlss`) when `nvngx_dlssg.dll` is linked.
- `VKD3D_CONFIG=pipeline_library_app_cache` keeps compiled pipelines in `ocean-bay`'s own disk cache instead of duplicating them in `vkd3d-proton.cache`.

### AMD

- Defaults `AMD_VULKAN_ICD=RADV`.
- `linux/setup.sh` fetches AMD's signed FidelityFX DLLs (SDK v2.4.0: loader, FSR 4 upscaler, frame generation; SHA-256 checked) into `~/.local/share/ocean-bay/fsr/` (`--skip-fsr` to skip; a failed download only warns and leaves FSR off). A release package already ships them in `bin/fsr`: nothing is fetched and that folder is used. `linux/run.sh` then sets `OCEAN_BAY_FSR_PATH` to that folder and enables FSR upscaling (`balanced`). A `OCEAN_BAY_FSR_PATH` of your own (a `Z:\...` Windows path) takes precedence.
- FSR 4 itself (not 3.1) and its ML frame generation need a Proton that reads `PROTON_FSR4_UPGRADE` and ships an `amdxc64.dll` exporting `UpdateFfxApiProviderEx` (GE-Proton 11, proton-cachyos). On AMD, when `PROTONPATH` is unset, the scripts pick the newest such Proton before Proton Experimental (which runs FSR 3.1 only) and `linux/run.sh` sets `PROTON_FSR4_UPGRADE=1`. The log's `runs=` on the `FSR: the title's upscaler context made` line says which version runs. Keep that Proton recent: GE-Proton 11-3 (July 2026) crashed RADV 26.2 in `vkCreateComputePipelines` right after host ray tracing started; GE-Proton 11-16 runs. `linux/tests/proton-selection.sh` tests this choice on fake Proton trees (no Steam or GPU needed); `ocean-bay-check` runs it. Frame generation: `OCEAN_BAY_FRAME_GENERATION=2x` with `OCEAN_BAY_FRAME_GENERATOR=fsr`.
- `OCEAN_BAY_AMD_GLASS_PREPASS=1` by default: the breakable-glass prepass is left out only for AMD's Windows compiler (`amdxc64`), which RADV is not.

---

## First-Run Shader Pre-Warming & Controls

- **Two-stage pipeline pre-warming**: on a cold first launch, `ocean-bay` pre-warms roughly `~60,000` startup pipelines while holding title input on the landing screen (`Compiling pipelines` bar at the top). Press **Cross (`X`) / `A` / `Enter`** after input unlocks to start loading, which triggers a second render-phase batch (`~23,500` pipelines). Both batches cache to disk for fast subsequent launches.
- **Overlays & windowing**:
  - `F9`: Toggle performance overlay.
  - `F10`: Toggle live `ocean-bay` settings menu (writes to `settings.ini`).
  - `Alt+Enter`: Toggle borderless fullscreen (`OCEAN_BAY_FULLSCREEN=on` starts in it).
- **Controllers & KB+M**: DualSense/DualShock 4 controllers work natively over Bluetooth/USB HID; once a controller button is pressed, keyboard-to-pad fallback steps aside automatically.

---

## Troubleshooting

- **Host ray tracing disabled / shader compile errors**: run `./linux/setup.sh` to install the native Microsoft `d3dcompiler_47.dll`. Wine's builtin may fail on `RWByteAddressBuffer::Load4`; the old 2013 Microsoft DLL can instead fail with `X3506: unrecognized compiler target 'cs_5_1'` or `vs_5_1`. Setup recognizes that exact old version and upgrades it to Windows SDK 10.0.28000.2705, saving the original as `d3dcompiler_47.dll.old-2013`. Other native DLL versions are left untouched. Check `play.log` for `host ray tracing: on` after starting the game; DLL presence alone does not confirm shader compilation.
- **`int3` / `0x80000003` crash at startup with custom resolution**: leave `OCEAN_BAY_RESOLUTION` unset on Series X builds. The title allocates a fixed 64 MiB 4K backbuffer arena and asserts if lower resolutions leave too much of that arena unused; `ocean-bay` scales the window automatically.
- **Blank/frozen window under X11 compositors (`picom`, etc.) or tiling WMs**: toggle fullscreen with your window manager or `Alt+Enter` so the compositor unredirects the swap chain window.
- **NVIDIA: the same long stalls every session although ocean-bay's pipelines load from its cache** (#1841): `linux/run.sh` turns on the NVIDIA driver's own shader disk cache in `$OCEAN_BAY_LINUX_CACHE/gl-shader-cache` (with `__GL_SHADER_DISK_CACHE_SKIP_CLEANUP=1`). If `play.log` shows the pipeline blobs loading with nothing refused or missing, but stalls of several seconds come back at the same places every session, check that cache: when its index files (`*.toc`) stop changing after a session while its data file keeps growing, the driver writes new shaders without indexing them and compiles them again next time. Quit ocean-bay, move the `gl-shader-cache` folder aside (or delete it) and start again; the driver rebuilds it during the next session. One report went from stalls of up to 90 s to a longest stall of 3.5 s after doing this.
- **Debugging stalls or black frames**: launch with `OCEAN_BAY_STALL_S=5` (dumps all thread stacks on stalls) or `OCEAN_BAY_CAPTURE=/tmp/ocean-bay-capture` (saves presented PNGs), e.g. `OCEAN_BAY_STALL_S=5 ./linux/run.sh`.
