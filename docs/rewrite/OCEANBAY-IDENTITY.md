# OceanBay identity and layout in 0.3.2

OceanBay 0.3.2 mixes the earlier OceanBay game-first layout with the newer
launcher's settings, diagnostics, migration, preparation and signed updater.

## Layout and media

The game-focused view uses horizontal Game, Display, Quality, Controls,
Advanced, Tools and OceanBay tabs. A help panel accompanies the settings.
The Play area stays visible while the main content scrolls. Controls and
panels use rounded corners.

Only Installed title appears in the public previews. The game image
comes from the installed game's package through the same cover-loading
path as the foundation. Preview capture uses OCEANBAY_PREVIEW_GAME_DIR to
select that installed package. Raw game artwork is not bundled.

UI images are configuration examples captured from the 0.3.2 launcher.
They do not contain measured gameplay FPS or invented playtime.

## OceanBay identity

Purple surfaces, sunset-pink emphasis, orange and violet accents follow
OceanBay's existing artwork. The launcher, installer, startup screen and
in-game overlay share the design data in launcher/design/tokens.json and
engine/assets/design/tokens.json.

The owner-approved Baylink emblem combines O and B into one monogram.
The launcher, installer, engine executable and documentation use its app-icon
and vector exports. Startup and overlay share one 256 by 256 alpha mask
rendered from the same SVG. The startup layout reserves
space for the OceanBay wordmark. It settles without continuous rotation
or pointer parallax. Installer intro, progress and success screens also use
the vector monogram, replacing the inherited 3D glyph and green halo.
Page changes use short fades. Hidden-window animation
suspension and reduced-motion handling remain.

Mona Sans replaces the main inherited display and text family. Static fonts
and their original SIL Open Font License are included. The upstream commit
and file hashes are recorded in [design-sources.json](design-sources.json).

Required original copyright and trademark notices remain in legal credits.
Hardware vendor marks identify the corresponding hardware.

## Design references

- [UI Layouts](https://github.com/ui-layouts/uilayouts) informed the grouped hero and component layout.
- [SmoothUI](https://github.com/educlopez/smoothui) informed restrained transitions and interactive states.
- [Pattern Craft](https://github.com/megh-bari/pattern-craft) informed layered background gradients.
- [Flexoki](https://github.com/kepano/flexoki) informed readable opaque text surfaces.
- [Mona Sans](https://github.com/github/mona-sans) supplies the primary font.

The interface is implemented in native WPF and Direct3D. The web references
serve as design inspiration.

## Previews




## Verification

- single-title preview, all seven tabs, repeat navigation and selection state.
- About-page checks across nine languages.
- Save-list contrast and modal restoration, including 100% and 150% scale.
- Display output and shape-control checks.
- Stable-feed package checks and engine switch checks.
- Shared design data and core text contrast of at least 4.5:1.
- Baylink counters at 12–96 px, settled pose and wordmark clearance tests.
- Startup vertex and pixel shader compilation.
- Launcher, installer and engine release builds.

This UI update does not establish a gameplay performance improvement.

## Logo assets

See [the complete logo kit](../../assets/brand/README.md) for vector masters,
outlined wordmark, horizontal and stacked lockups, monochrome and reversed
variants, app icons, web icons, presentation board and usage rules.
