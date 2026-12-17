# OceanBay 0.3.2 achievement and animation verification

## Result and scope

The local progress ledger and selected-profile migration pass their automated
checks. The supplied achievement sound is wired to successful new unlocks.
**The complete achievement feature does not pass acceptance:** the gallery,
picture notifications, descriptions and gamerscore in notifications are not
connected in this launcher/runtime. The reference catalog has 55 distinct
names and descriptions and 55 64×64 RGB icons, but only one entry has an ID.
54 IDs are missing, and trophy classifications do not supply Xbox gamerscore.
No real profile was unlocked or changed for these tests.

[All 55 reference icons and descriptions](../images/0.3.2/verification/achievement-asset-audit.png)
are shown on a diagnostic asset sheet. This image is not an in-app gallery,
player progress, gameplay, or a completed-feature claim.

## Progress and migration

`cargo test --release --manifest-path engine/Cargo.toml -p ocean-bay-hle --test achievement_progress`
passes five tests. They cover endpoint validation, wrong-title refusal,
monotonic progress, original unlock timestamps, duplicate suppression,
corrupt-file preservation, 55 synthetic fixture IDs, per-profile isolation,
PCM format, explicit mute and one notification signal for one new unlock batch.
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

[Fade start](../images/0.3.2/verification/fade-start.png) ·
[Fade middle](../images/0.3.2/verification/fade-middle.png) ·
[Fade end](../images/0.3.2/verification/fade-end.png) ·
[Pulse](../images/0.3.2/verification/pulse-running.png) ·
[Held](../images/0.3.2/verification/pulse-held.png) ·
[Reduced motion](../images/0.3.2/verification/reduced-motion.png)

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

[Motion overview](../images/0.3.2/verification/motion-overview.png) · [Installer frame samples](../images/0.3.2/verification/installer-frames.png) · [Sound setting](../images/0.3.2/verification/achievement-sound-setting.png)

Installer frame export produced 114 images using the current 0.3.2 version and selected capture language. These sample renders check branding and progress states; WPF clock tests separately check live motion.
