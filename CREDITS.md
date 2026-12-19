# OceanBay credits

**OceanBay: Julio Cacko and the OceanBay contributors.**

## Foundation and integrated work

- Thanos 6.2 Doomsday and its contributors (GPL-3.0-or-later) informed the
  [standby heap experiment](docs/standby-diagnostics.md). OceanBay adapts the
  headroom checks in `crates/foolery-gpu/src/heaps.rs` to variable-size texture
  heaps. SHA-256 of the supplied reference file is
  `6fbd9cb05607b17c7c505cb35678b03f3962ea111c82c8074bb4e4fccd74095b`.
- [VarIable Weather Everywhere](https://github.com/Adstar123/VarIable-Weather-Everywhere)
  — Adstar123 and its credited contributors; fixed-weather benchmark component,
  revision `897d424518080b14be35bad5f55dadbf7fba8804`; GPL-3.0-or-later.
  OceanBay adds mapped-image discovery and disabled benchmark hotkeys.
  Falling-rain input synchronization follows VODKA Rain Fix revision
  `18b1fcf3b8c035ccab46975557cbe4fde0d71f6b`, credited to kGierek and Enlil,
  based on KetcappDev's MIT Rain Fix; GPL-3.0-or-later adaptation.
- Mandy 2.1.0 — its contributors; GPL-3.0-or-later. The supplied source tree
  informs bounded decoded-zlib RAM caching, an independent plain-zlib disk tier
  and NVIDIA constant-float lowering experiments, title-audio priority retention,
  checksum-verified archive recovery and hash-scoped finite decal math.
  Its source has no Git metadata;
  the 630-file Rust/Cargo/C/header/license fingerprint is
  `737ae072135499e19d7fd4379a2f70b46de403568d2216d9171dd583599883eb`.
  Mandy's legacy-multiply path credits longroad `630bdb4` and VIctory-RTX
  `7ef45ba4`; those origins are retained in OceanBay's adapted source.
  These adaptations do not establish Mandy's advertised FPS gains in OceanBay.
- [VODKA](https://github.com/skuza-oss/vodka) — skuza and the credited contributors;
  experimental 4 MiB device-copy heap sizing informed by v0.7.7,
  `6a4f304a73eb96a7ba3504a956ec93f4d6527614`; GPL-3.0-or-later.
  OceanBay retains its own allocation and retirement rules. Slot reuse and the
  upstream performance percentages are not claimed by this sizing experiment.
- [larp-more-better](https://github.com/larp-more-better/larp-more-better) — its contributors;
  full-resolution reflection temporal-cache correction from
  `af6892cd7fdbc01c58297fcfe3ffffb17198d8f6`, adapted to both shader translators;
  GPL-3.0-or-later.
- XEL — the XEL and XCL contributors, including original XCL work credited to
  ElHombreAlex and bmjask; frame-rate-aware speculative pipeline scheduling adapted
  from source snapshot `7887e8800818c1918ed29c65a0833c03eaa55628`;
  GPL-3.0-or-later. OceanBay leaves this policy opt-in pending hardware benchmarks.
- Kelvaroq 0.3.1-test.46 — original Kelvaroq contributors; GPL-3.0-or-later.
  OceanBay adapts this foundation with its own identity, launcher work and integrations.
- [Clancy / ka1qux](https://github.com/ka1qux/clancy-larp) — MVFG code and shaders,
  and DittoSR integration, adapted from commit
  `724336de6f501d2cda40bce5a341db153f1ad801`; GPL-3.0-or-later.
  Earlier shader origins remain identified in their source comments.
- [VIrage](https://github.com/VIrage-bench/VIrage) — the VIrage Team;
  benchmark credits also identify enzo_frnt and team; MIT.

## Inherited upstream project credits

The foundation records the following project provenance in NOTICE. These credits
include inherited contributions; they do not claim that each project supplied
new code directly to OceanBay. Original author and license details are retained.

- [VIctory](https://github.com/Marvisak/VIctory) — GPL-3.0-or-later; Marvisak and the VIctory contributors
- [larp](https://github.com/larpcity/larp/tree/stock-original) — GPL-3.0-or-later; CNF and the larp contributors
- [Darner](https://github.com/tyr0nsur/Darner) — GPL-3.0-or-later; TrustNo1, readmet3xt-lab, Marvisak, fxceless, avatarmanz, codec-d, DexNom, Belobug and the Darner contributors
- [VODKA](https://github.com/skuza-oss/vodka) — GPL-3.0-or-later; skuza and the VODKA contributors
- jaxe — GPL-3.0-or-later; MrEikka and the jaxe contributors GPL-3.0-or-later; RicerBoy and the DropItLikeItsHot contributors
- [VIctory-Kibagami-NVIDIA](https://github.com/kibagami-nc/VIctory-Kibagami-NVIDIA) — GPL-3.0-or-later; kibagami-nc and contributors
- [cold-project-vi](https://github.com/felicienradio/cold-project-vi) — GPL-3.0-or-later; felicienradio and contributors
- [VIctory-AMD-4K](https://github.com/elaboratecl/VIctory-AMD-4K) — GPL-3.0-or-later; elaboratecl and contributors
- [Vice-Tay](https://github.com/TaynanGT/Vice-Tay) — GPL-3.0-or-later; TaynanGT and contributors
- [Project-VI](https://github.com/hello3928/Project-VI) — GPL-3.0-or-later; hello3928 and contributors
- GimzzyLarp — GPL-3.0-or-later; Modifications Copyright (C) 2026 GIMZZY
- [OceanDrive](https://oceanport.site/SpaYco/OceanDrive) — GPL-3.0-or-later; SpaYco and the OceanDrive contributors
- [larp (SousaTrashBin)](https://github.com/SousaTrashBin/larp) — GPL-3.0-or-later; SousaTrashBin and contributors
- larp-frontier — GPL-3.0-or-later; cuddlyblanket and contributors
- [larp-amd-mix](https://github.com/unluckiestly/larp-amd-mix) — GPL-3.0-or-later; unluckiestly and the LarpCity contributors
- [Kestrel](https://github.com/AGVibecoder/Kestrel) — GPL-3.0-or-later (as a fork of larp); AGVibecoder and contributors
- [vespera](https://github.com/JonathanMXO/vespera) — GPL-3.0-or-later; JonathanMXO and contributors
- [Delusion](https://github.com/DelusionalWizard/Delusion) — GPL-3.0-or-later; DelusionalWizard and contributors
- [wizardslop](https://github.com/wizard369op/wizardslop) — GPL-3.0-or-later; wizard369op and contributors
- [victory-fork (RipcuBAN)](https://github.com/RipcuBAN/victory-fork) — GPL-3.0-or-later; RipcuBAN and contributors
- [bandaid](https://github.com/dasidk/bandaid) — GPL-3.0-or-later; dasidk and contributors
- [XCL](https://github.com/xcl-dev/xcl) — GPL-3.0-or-later; ivall and the XCL contributors
- [Mesa](https://gitlab.freedesktop.org/mesa/mesa) — MIT; Copyright (c) 2018 Valve Corporation
- [VIrage](https://github.com/VIrage-bench/VIrage) — MIT; Copyright (c) 2026 The VIrage Team
- [FFmpeg](https://ffmpeg.org) — LGPL-2.1-or-later, used under GPL-3.0-or-later; the FFmpeg developers
- [victory-fork](https://github.com/fxceless/victory-fork) — GPL-3.0-or-later
- [VIctory-Neo](https://github.com/KyleS98/VIctory-Neo) — GPL-3.0-or-later
- [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) — GPL-3.0-or-later
- [VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX) — GPL-3.0-or-later
- [RAZDA4A-XEN](https://github.com/crossducking/RAZDA4A-XEN) — GPL-3.0-or-later
- [foxhound](https://github.com/readmet3xt-lab/foxhound) — GPL-3.0-or-later
- [VIctory (DexNom)](https://github.com/DexNom/VIctory) — GPL-3.0-or-later
- [mavis-9070xt](https://github.com/mavis140/mavis-9070xt) — GPL-3.0-or-later
- [VIctory_sm86](https://github.com/whiteh4cker-tr/VIctory_sm86) — GPL-3.0-or-later
- [victory-nvidia-megafork](https://github.com/rorodev6/victory-nvidia-megafork) — GPL-3.0-or-later
- [playablegames-peppa](https://github.com/Peppacodes/playablegames-peppa) — GPL-3.0-or-later
- [VIctory-NVIDIA-LowStutter](https://github.com/tiadiff/VIctory-NVIDIA-LowStutter) — GPL-3.0-or-later
- [MiniVI](https://github.com/Androtim/MiniVI) — GPL-3.0-or-later
- [Kitty6](https://github.com/kitty-core/Kitty6) — GPL-3.0-or-later
- [zslayer-pc-port-runtime](https://github.com/ZSlayerHQ/zslayer-pc-port-runtime) — GPL-3.0-or-later
- [mandy-port](https://github.com/bolado-dev/mandy-port) — GPL-3.0-or-later
- [LNX-victory](https://github.com/Linox-IDK/LNX-victory) — GPL-3.0-or-later
- [ScarlettPort](https://github.com/ZigZagBoi1/ScarlettPort) — GPL-3.0-or-later (its engine/ part)
- [VIPRY](https://github.com/privacydied/VIPRY) — GPL-3.0-or-later
- [VI-BR-PORT](https://github.com/edsuuu/VI-BR-PORT) — GPL-3.0-or-later
- [VIctory-RTX3090](https://github.com/all3n1k/VIctory-RTX3090) — GPL-3.0-or-later
- [VIctory-NVIDIA-Hybrid](https://github.com/Bebrik229/VIctory-NVIDIA-Hybrid) — GPL-3.0-or-later
- [VIctory-Hydra](https://github.com/ToLIManl/VIctory-Hydra) — GPL-3.0-or-later
- [NVIctory](https://github.com/n-romanovich/NVIctory) — GPL-3.0-or-later
- [VItoriaBr](https://github.com/uiliannn/VItoriaBr) — GPL-3.0-or-later
- [VIctory-Fast](https://github.com/maren-halv/VIctory-Fast) — GPL-3.0
- [CCS03](https://github.com/JozefDeTremmerie/CCS03) — GPL-3.0-or-later
- [LarpCity larp](https://github.com/larpcity/larp) — GPL-3.0-or-later
- [larp-xmem](https://github.com/DekompileDisDih/larp-xmem) — GPL-3.0-or-later
- [larp-amd](https://github.com/iceboerg00/larp-amd) — GPL-3.0-or-later
- [vodka-rdna](https://github.com/VGLALALA/vodka-rdna) — GPL-3.0-or-later
- [SHADDER](https://github.com/shadder6/SHADDER) — GPL-3.0-or-later
- [nerr-fork](https://github.com/larp-dan/nerr-fork) — GPL-3.0-or-later
- [POLSKAGUROM](https://github.com/polackangry/POLSKAGUROM) — GPL-3.0-or-later; Modifications Copyright (C) 2026 GIMZZY
- [gimzzy-larp-mouse-keyboard](https://github.com/IndianStalker/gimzzy-larp-mouse-keyboard) — GPL-3.0-or-later; Modifications Copyright (C) 2026 GIMZZY
- [SomeRandomGame](https://github.com/NoneNameDev/SomeRandomGame) — GPL-3.0-or-later
- [SAS-CNF-LARP-LAUNCHER](https://github.com/SASKOMANDO/SAS-CNF-LARP-LAUNCHER) — GPL-3.0-or-later
- [thanos-larp](https://github.com/LovelyCrybaby/thanos-larp) — GPL-3.0-or-later (as a fork of larp)

## Studied projects and references

The following are recorded as references in the foundation's NOTICE, which
states that no code from this reference group remains in the foundation.

- [Cemu](https://github.com/cemu-project/Cemu)
- [Dolphin](https://github.com/dolphin-emu/dolphin)
- [Eden](https://github.com/eden-emulator/mirror)
- [RPCS3](https://github.com/RPCS3/rpcs3)
- [Ryujinx](https://git.ryujinx.app/ryubing/ryujinx)
- [shadPS4](https://github.com/shadps4-emu/shadPS4)
- [xemu](https://github.com/xemu-project/xemu)
- [Xenia Canary](https://github.com/xenia-canary/xenia-canary)
- [AnyXboxX](https://github.com/LooperSalty/AnyXboxX)
- [larp-weather-fix](https://github.com/sov87/larp-weather-fix)
- [rrdna3](https://github.com/realdody/rrdna3)
- [truekeys](https://github.com/FiveNine/truekeys)
- [vodka-reflex2-framewarp](https://github.com/tomk134/vodka-reflex2-framewarp-public)

- [larp-more-better](https://github.com/larp-more-better/larp-more-better) — reviewed
  project reference and migration compatibility; no additional code provenance is asserted here.

## OceanBay design, logo and type

- [Mona Sans / GitHub](https://github.com/github/mona-sans) — primary typography;
  SIL Open Font License 1.1. The wordmark uses outlined Mona Sans SemiBold.
- [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) and
  [Silkscreen](https://github.com/googlefonts/silkscreen) — their project authors;
  SIL Open Font License 1.1. Original font notices remain included.
- [Lucide](https://github.com/lucide-icons/lucide) — icons, ISC license.
- [UI Layouts](https://github.com/ui-layouts/uilayouts),
  [SmoothUI](https://github.com/educlopez/smoothui),
  [Pattern Craft](https://github.com/megh-bari/pattern-craft), and
  [Flexoki](https://github.com/kepano/flexoki) — visual design references.
  OceanBay's corresponding interface code is native WPF and Direct3D.
- [logo-design-skill / kaankiziltug](https://github.com/kaankiziltug/logo-design-skill)
  — identity design workflow. Baylink is original OceanBay vector artwork;
  reference-library logos are not distributed as OceanBay assets.

## Achievement notification sound

Julio Cacko supplied `achievement-mp3-sound.mp3` for OceanBay. The original is
retained as `assets/achievements/unlock.mp3`; native playback uses a PCM WAV
conversion with no gain adjustment or audio effects. Source hashes and
conversion details are in `assets/achievements/sound-source.json`.

## Embedded and distributed components

| Component | Licence | Text |
|---|---|---|
| SDL3 (`SDL3.dll`) | zlib | `licenses/SDL3-zlib.txt` |
| AMD Radeon Anti-Lag 2 SDK (DirectX 12) | MIT | `licenses/AMD-Anti-Lag-2-MIT.txt` |
| AMD FidelityFX SDK, FSR (`fsr\`) | MIT | `licenses/FidelityFX-SDK-MIT.txt` |
| Intel XeSS SDK 3.0.2: super resolution, frame generation and Xe Low Latency (`xess\libxess.dll`, `xess\libxess_fg.dll`, `xess\libxell.dll`, unmodified binaries) | Intel Simplified Software License (October 2022) | `licenses/Intel-XeSS-SDK.txt`, `licenses/Intel-XeSS-SDK-third-party-programs.txt` |
| NVIDIA DLSS, DLSS Ray Reconstruction and DLSS frame generation (`streamline\`) | NVIDIA RTX SDK | `licenses/NVIDIA-DLSS.txt`, `licenses/NVIDIA-Reflex.txt` |
| NVIDIA Streamline 2.14.16 (`streamline\sl.*.dll`: DLSS frame generation on RTX 20 and 30, unofficial) | MIT | `licenses/NVIDIA-Streamline-MIT.txt` |
| Microsoft DirectX 12 Agility SDK (`D3D12\`) | Microsoft (licence terms) | `licenses/D3D12-Agility-SDK-Microsoft.txt` |
| D3D12 Memory Allocator (in the engine) | MIT | `licenses/D3D12MA-MIT.txt`, `licenses/D3D12MA-NOTICES.txt` |
| mimalloc 3.3.2 and `libmimalloc-sys` 0.1.49 (in the engine) | MIT | `licenses/mimalloc-MIT.txt`, `licenses/libmimalloc-sys-MIT.txt` |
| NVIDIA Image Scaling SDK (in the engine) | MIT | `licenses/NIS-MIT.txt` |
| AMD FidelityFX CAS 1.20190610 (in the engine) | MIT | `licenses/FidelityFX-CAS-MIT.txt` |
| AMD texture addressing tables (in the engine) | MIT | `licenses/AMD-addrlib-MIT.txt` |
| fast-bcpack 0.2.0 (BCPack decoder, in the engine) | MIT OR Apache-2.0, used under MIT | `licenses/fast-bcpack-MIT.txt`, `licenses/fast-bcpack-NOTICES.md` |
| Mesa ACO opcode list (GFX10 tables, in the engine) | MIT | `licenses/GFX10-Opcode-Tables-MIT.txt` |
| AMD machine-readable RDNA 2 ISA (GFX10 tables, in the engine) | MIT | `licenses/AMD-Machine-Readable-ISA-MIT.txt` |
| FFmpeg WMA Pro tables (XMA2 decoder, in the engine) | LGPL-2.1-or-later, used under GPL-3.0-or-later (section 3 of the LGPL-2.1) | `licenses/FFmpeg-LGPL-2.1.txt` |
| MFG Unlocker (`mfg-unlocker\`) | MIT | `licenses/MFG-Unlocker-MIT.txt`, `licenses/MFG-Unlocker-NOTICE.md` |
| Dear ImGui, in MFG Unlocker | MIT | `licenses/MFG-Unlocker-ImGui-MIT.txt` |
| MinHook, in MFG Unlocker | BSD-2-Clause | `licenses/MFG-Unlocker-MinHook-BSD-2-Clause.txt` |
| Ultimate ASI Loader, in MFG Unlocker | MIT | `licenses/MFG-Unlocker-Ultimate-ASI-Loader-MIT.txt` |
| Mona Sans (launcher, installer and overlay) | OFL-1.1 | `engine/licenses/OFL-MonaSans.txt` |
| Plus Jakarta Sans, JetBrains Mono and Silkscreen fonts (in the engine) | SIL Open Font License 1.1 | `licenses/OFL-1.1-fonts.txt` |
| Lucide icons (in the engine) | ISC | `licenses/ISC-lucide.txt` |
| Kelvaroq | GPL-3.0-or-later | `licenses/GPL-3.0.txt` |


This credits index supplements NOTICE, THIRD_PARTY.md, LICENSE and the component
license files. Those originals remain authoritative for copyright and licensing.
Dependency lockfiles and source headers retain further package and author metadata.
Product names here identify credited projects; they do not imply endorsement.

The optional experimental Vulkan translation runtime uses
[vkd3d-proton](https://github.com/HansKristian-Work/vkd3d-proton) by its project
authors (LGPL-2.1-or-later) and [DXVK](https://github.com/doitsujin/dxvk) by Philip
Rebohle and contributors (zlib/libpng license). Its staging script includes the
upstream license notices and records exact versions and source URLs.

The optional NVIDIA translation bridge uses
[DXVK-NVAPI](https://github.com/jp7677/dxvk-nvapi), by Jens Peters, Krzysztof Bogacki and contributors,
under the MIT license. Its notices and pinned source URL accompany the optional payload.

PengVIn contributors (GPL-3.0) provided the reference for physical pool headroom
and first-use shader preparation. OceanBay uses its own local pipeline records.
PengVIn source on Radicle `rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b`.


[SumoNoir Achievements v3.2.0](https://github.com/Sumo1433/SumoNoir-Achievements/releases/tag/v3.2.0)
by SumoNoir (Sumo1433) supplied the ID reference and the optional in-game menu.
The adapted menu uses the [MIT license](launcher/scripts/achievement_menu/LICENSE)
and [upstream notice](launcher/scripts/achievement_menu/NOTICE). The license
does not cover third-party game text or artwork.
