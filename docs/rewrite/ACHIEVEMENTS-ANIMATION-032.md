# OceanBay 0.3.2 achievement and animation verification

## Current development build

The 54 service IDs now follow SumoNoir v3.2.0, matched by unique normalized
English names. ID 1 now displays Just Like Paradise. In The Beginning… uses
ID 43. The 0G platinum is separate. The shared catalog preserves the existing
picture order, 1,000G total and original progress files. The previous ID 1
label no longer applies. These mappings have not all been observed live.

The native observer accepts numeric and string identifiers, filters unrelated
actions, and handles a trailing NUL. The launcher lists the five newest dated
unlocks. The optional menu is documented in
[the adapter guide](../../launcher/scripts/achievement_menu/README.md).

## Historical result and scope

### Unreleased work, 17 December 2026

The launcher now includes a selected-profile gallery with 55 pictures, names,
descriptions and verified gamerscore totaling 1,000G. Its WPF check passes in
all nine interface languages at 1280×720 and 2560×1080. Tab navigation closes
the gallery. Private capture
shows catalog entries without inventing player progress. Achievement names
and descriptions currently retain the English catalog text.

The native notification path now accepts color pictures and queues complete
unlock batches. Both updated D3D12 overlay shader entrypoints compile. The
supplied sound is triggered when a notification first appears, rather than
while its presentation is held during loading. Runtime picture rendering,
animation timing and sound synchronization still need visual verification.
The GPU unit-test target currently fails to compile because existing test
modules are missing; its notification queue test is therefore not recorded
as passing. No assertions or checks were removed.

Only one game ID is verified. The other 54 entries remain explicitly unmapped.
Public guide positions were not substituted for Xbox service IDs. The reviewed
larp-more-better source at `af6892cd7fdbc01c58297fcfe3ffffb17198d8f6`
contains no achievement definitions. Synthetic ledger tests do not close this gap.

24 Python checks pass, including catalog/picture alignment, 55 unique names,
verified score total and the supplied audio hashes. The new launcher also
passes motion, sound-preference, layout and local-only network checks.

### Published 0.3.2 behavior

The local progress ledger and selected-profile migration pass their automated
checks. The supplied achievement sound is wired to successful new unlocks.
**The complete achievement feature does not pass acceptance:** the gallery,
picture notifications, descriptions and gamerscore in notifications are not
connected in this launcher/runtime. The reference catalog has 55 distinct
names and descriptions and 55 64×64 RGB icons, but only one entry has an ID.
54 IDs are missing. The fifth catalog column already supplies some Xbox gamerscore values; the previous audit incorrectly described gamerscore as absent.
No real profile was unlocked or changed for these tests.

Private capture
are shown on a diagnostic asset sheet. This image is not an in-app gallery,
player progress, gameplay, or a completed-feature claim.

## Progress and migration

`cargo test --release --manifest-path engine/Cargo.toml -p ocean-bay-hle --test achievement_progress`
passes five tests. They cover endpoint validation, wrong-title refusal,
monotonic progress, original unlock timestamps, duplicate suppression,
corrupt-file preservation, 55 synthetic fixture IDs, per-profile isolation,
PCM format, explicit mute and one sound signal for one new unlock batch in the
published implementation. Unreleased tests instead require silence until a
notification is first shown.
Synthetic IDs verify ledger behavior; they do not identify the 54 unmapped game entries.
Tests suppress actual audio; Windows separately accepted playback of the selected
PCM clip. That confirms API playback acceptance, not audibility on a muted system.
System volume and mute were unchanged.

Launcher saveImportFolder, saveImportFiles, saveRefuse and saveDelete suites pass.
Valid percentages and timestamps follow the selected saves. Corrupt achievement
files require a choice, preserve originals, and do not silently replace progress.

## Animations

The oceanBayMotion suite exercises real WPF animation clocks with an off-screen
window. Entry opacity advanced 0.000 → 0.861 → 1.000 in the final run; pulse stayed within bounds;
hold stopped animation, visible resume restarted it, and static mode applied the
final state immediately. Motion helpers now also respect Windows' client-area
animation setting. The installer skips its intro when animations are disabled.

Private capture ·
Private capture ·
Private capture ·
Private capture ·
Private capture ·
Private capture

These are labeled test fixtures, not gameplay screenshots. Native startup tests
cover finite geometry, three open counters, settled pose, no pointer-following
rotation and wordmark clearance. All six startup shader entrypoints compile.
Installer intro, progress and success screenshots show Baylink rather than the
inherited rotating glyph. Full achievement-notification animation cannot be
verified while that presentation feature is absent.

## Presentation-board review

Fixed all six reported findings: five kicker blocks removed and cramped label
padding increased. Mockup containers gained interior space. The Baylink shape,
palette and approved identity remain. No suppressions were added; none of the
six reported issues were intentionally left standing.

## Release status

[OceanBay 0.3.2](https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.2)
was published as the current identity and local-sound update after the implemented
paths and packages passed their checks. Gameplay performance, full achievement
presentation, one-hour stability and Linux/Proton validation remain open; see
RELEASE-STATUS.md and release notes.

Private capture · Private capture · Private capture

Installer frame export produced 114 images using the current 0.3.2 version and selected capture language. These sample renders check branding and progress states; WPF clock tests separately check live motion.
