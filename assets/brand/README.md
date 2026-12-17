# OceanBay logo kit — Baylink

Approved by the project owner on 17 December 2026 for OceanBay 0.3.2.
The connected O and B form a compact identifier. All three counters are real
transparent holes. Original SVG geometry is the source of truth.

![OceanBay](oceanbay-horizontal.png)

## Files

- [Symbol master](oceanbay-symbol.svg), [outlined wordmark](oceanbay-wordmark.svg),
  [horizontal lockup](oceanbay-horizontal.svg), [stacked lockup](oceanbay-stacked.svg).
- [Exports](kit/): black, white, pink and purple symbols; black, white and pink
  lockups; PNG previews; app icon; favicon; 180/192/512 px web icons and manifest.
- [Windows ICO](oceanbay.ico): 16, 24, 32, 48, 64, 128 and 256 px entries.
- [Presentation board](presentation.html): software use cases and approved rationale.
- [Source and asset hashes](../../docs/rewrite/design-sources.json).

## Usage

Pink #FF77B8 identifies OceanBay on purple #2D1938. Use purple or black on
light surfaces and white on dark surfaces when color is unavailable.
RGB: pink 255/119/184; purple 45/25/56. Approximate process CMYK:
pink 0/53/28/0; purple 20/55/0/78. These are screen-first colors;
CMYK conversion depends on the printer profile. No Pantone match is specified.

Keep clear space of at least 24/256 of the symbol width on every side.
Symbol minimum: 16 px in navigation; the tested 12 px overlay counter is
reserved for compact runtime HUD use. App-icon tiles already include padding.
Horizontal lockup minimum: 160 px wide. Stacked lockup minimum: 120 px wide.
Use the unaltered symbol at small sizes; its three counters must stay open.

Do not stretch, rotate, outline, add shadows, close the holes, replace the
letterforms, or apply unapproved gradients. Use the supplied one-color files.
Pink text is an accent on dark surfaces; use the interface text palette for
body text on light backgrounds. Keep the logo separate from third-party artwork.

The wordmark uses Mona Sans SemiBold converted to vector outlines.
The unmodified typeface and SIL Open Font License remain in
[the launcher font license](../../launcher/licenses/OFL-MonaSans.txt).
Logo source and derivatives follow the repository license. Third-party
reference logos from the design skill are not distributed in this kit.

## Verification and delivery

The SVG audit found no issues in the symbol. The mask preserves all three
counters at 12, 16, 24, 64 and 96 px. Startup tests cover finite quad geometry,
wordmark clearance and a settled pose without continuous rotation. Visual
reviews include actual 16/32/64 px, black, white, pink and purple backgrounds.
A single 64 KiB immutable alpha mask supplies startup and overlay; startup
uses two triangles and releases its resources with its window.
The three runtime ICO copies are byte-identical. See release notes for
remaining gameplay and platform limitations. Approval is not trademark clearance.
