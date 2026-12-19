# DirectX 12 and experimental Vulkan

OceanBay keeps DirectX 12 as its default. The optional Windows Vulkan mode runs
the existing D3D12 renderer through vkd3d-proton and DXVK's shared DXGI. It is an
experimental translation path, not a second native scene renderer. Full gameplay,
ray tracing, upscaler interoperability and recovery still require validation.
No performance gain or stable 30 FPS is claimed from changing the backend.

The launcher offers **Graphics API** on its Upscaling page. Changes take effect
on the next launch. Vulkan is unavailable unless its isolated runtime is present.
Game launch and shader preparation select the same backend. A missing Vulkan
runtime produces an error instead of falling back to DirectX 12.

## Staging the optional runtime

Run with Python 3.14 or newer, which supports Zstandard tar archives:

```powershell
python launcher/scripts/build_vulkan_runtime.py --native C:/OceanBay/App/native --archives C:/OceanBay-build/downloads
```

On NVIDIA, add `--nvapi` to include the experimental DXVK-NVAPI bridge. OceanBay
preloads this app-local bridge before creating a Vulkan device. Loading it later
can leave NGX using the native D3D12 NVAPI implementation, which rejects the
translated device. `dlss-probe` tests NGX initialization and a small DLSS feature
without loading the title. A successful probe does not establish full gameplay stability.

The script verifies pinned SHA-256 archive hashes, copies the complete engine
payload to `native/renderers/vulkan`, and places the translation DLLs there.
It leaves the original native payload and system DLLs untouched. It refuses to
overwrite an existing Vulkan runtime. The runtime includes upstream license and
author files plus `runtime.json` with provenance, source URLs and DLL hashes.
Public distribution must include the corresponding sources and applicable notices.

DXVK's `d3d11.dll` accompanies its `dxgi.dll`: the splash window also creates a
D3D11 device. Mixing native D3D11 with DXVK DXGI caused a startup access violation
in the focused Windows test. `dxvk.conf` preserves the real adapter identity
instead of reporting an NVIDIA GPU as AMD, so hardware-specific choices use the
correct vendor. Both files are required by the launcher runtime checks.

Pinned versions are vkd3d-proton v3.2 (LGPL-2.1-or-later) and DXVK v3.2.1
(zlib/libpng license). See [vkd3d-proton](https://github.com/HansKristian-Work/vkd3d-proton/tree/v3.2)
and [DXVK](https://github.com/doitsujin/dxvk/tree/v3.2.1).
The optional [DXVK-NVAPI](https://github.com/jp7677/dxvk-nvapi/tree/v0.9.3) bridge
is pinned to v0.9.3 (MIT). Its DLLs remain inside the experimental runtime folder.

For command-line launches, set `OCEANBAY_RENDER_BACKEND` to `d3d12` or `vulkan`.
The launcher stores its choice separately in its preferences. It does not change
the game's graphics settings, display resolution, texture quality or ray tracing.
Vulkan caches live under the console-specific cache's `renderers/vulkan` folder.
`VKD3D_SHADER_CACHE_PATH` names that directory, not an individual cache file.
Native caches remain at their existing location.

## Focused verification

`oceanbay-engine.exe render-probe` creates the production GPU device without
loading a title. It reports mesh shader support, ray tracing tier and loaded
runtime DLL paths. Run it from each runtime's folder to confirm which DLLs load.
Device creation alone does not prove full game compatibility.

The GPU memory fix preserves reference and fence lifetime checks. Under critical
or over-budget pressure, unused copies now retain a three-frame grace alongside
the existing five- or two-second minimum age. Previously, 150- and 60-frame
minimums delayed eviction to 50 and 20 seconds at 3 FPS. No visual settings change.

After device removal, a recovery marker now lives in the persistent cache as well
as the diagnostic log folder. Changing `OCEANBAY_LOG_DIR` between launches no longer
loses the request for DRED diagnostics. A normal installation already used a stable
log folder; the defect affected runs that selected a different log directory.
Shader preparation reads this marker without consuming the next game's request.
This improves crash diagnosis and does not establish that device loss is fixed.

Full benchmark runs remain stopped at the user's request. Existing crash dumps,
partial measurements and frozen comparison binaries remain preserved.

The short DX12 downtown session completed 60 seconds with DLSS observed at
1920×1080 to 2560×1440, frame generation off and the desktop still at 4K. It
remained over the VRAM budget and did not establish stable 30 FPS. Play Now now
also bypasses the full render-phase backlog; default full preparation still waits.
Cold-cache compatibility tests must not be used as release performance evidence.

On the RTX 3070, pairing DXVK D3D11 with DXGI cleared the splash crash.
Early loading of the optional NVAPI bridge let the DLSS feature probe complete
and the game initialize DLSS. The Vulkan session still stalled before the
downtown route started. Captured stacks showed first-use pipeline creation and
render jobs waiting for shader compilation. Disabling slow-first scheduling
alone did not restore responsive gameplay. Keep DirectX 12 as the default.

## Experimental memory and shader policies

Both switches are opt-in. Set them in the process environment before launch.

- `OCEANBAY_CARD_PHYSICAL_ROOM=pool` keeps the larger of one eighth of physical
  VRAM and 1,280 MiB below 15 GiB or 2,048 MiB at and above 15 GiB. The reserve
  is capped at half of capacity. On an 8 GiB card with NVML this requests
  1,280 MiB of physical headroom. Live allocations can exceed this target.
  The OS budget, explicit numeric overrides, and resource lifetime checks remain in force.
- `OCEANBAY_PIPELINE_FIRST_USE=1` changes the order of the historical slow
  queue. Local draws and dispatches alternate in recorded order, followed by
  unknown jobs sorted by cost. Variants use the base pipeline's rank. This
  does not skip shader preparation or mix backend caches. Live requests retain
  priority. Disabling the slow queue also disables this scheduling experiment.

## Native Vulkan development

The launcher still uses the translation runtime for Vulkan. The isolated tool
in `engine/tools/native-vulkan` requires a Vulkan 1.3 device with dynamic rendering,
a graphics and compute queue, host-coherent memory, Rust, and the Vulkan SDK
with `glslc` on PATH. Run from the repository root.

```powershell
cargo run --locked --manifest-path engine/tools/native-vulkan/Cargo.toml -- "RTX 3070"
```

It queries local heap capacity and optional VK_EXT_memory_budget counters,
dispatches a compute shader and renders an offscreen triangle. It validates
every result and pixel by readback. This path has no game swapchain or DLSS.

For a separate shader translation test, pass a trusted PengVIn checkout and an existing
OceanBay shader cache to the following command. The checkout is compiled as a
local Rust dependency and requires its declared Rust version. The validation
tool streams translated modules to `spirv-val` without saving them.

```powershell
python engine/tools/native-vulkan/check_translation.py <source-root> <created-shaders.bin> --adapter "RTX 3070"
```

The sample covers the first eight compute, eight vertex and eight pixel stages within 512 records, using
indexed descriptors and rebased addresses. Without an adapter this checks SPIR-V structure only. With an adapter it also
creates NVIDIA Vulkan compute pipelines using a compile-only descriptor layout.
No translated game shader is dispatched. This check requires Vulkan 1.3 and
256-byte push constants. The standalone triangle and compute tests exercise
their own shaders only.
The native renderer still needs matching descriptor tables, address mapping,
stage linkage, synchronization, ray tracing and presentation before gameplay.


`OCEANBAY_POOL_COMPACTION=1` enables the optional fragmentation threshold for
bounded mip evacuation. Under critical pressure it requires 256 MiB of free
space and at least one eighth of the tracked pool free. Otherwise it requires
768 MiB and one quarter free. Cached-only drops and previously sliced passes
remain eligible. The setting does not force eviction of referenced resources.
