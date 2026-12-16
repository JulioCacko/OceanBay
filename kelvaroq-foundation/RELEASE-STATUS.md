# Rewrite release status

This staged foundation is not a release candidate. It contains Kelvaroq source
and must not be distributed as an OceanBay release yet.

Remaining release gates:

- Review remaining Kelvaroq product names and upstream guides. The launcher,
  engine, installer, application-data paths, and installer identity have been
  rebranded; upstream copyright and license notices are retained. Review all
  third-party distribution terms before packaging.
- Validate the MVFG and DittoSR integrations against actual gameplay and the
  DittoSR runtime. MVFG shader compilation and generator selection pass; visual
  quality, frame pacing, and GPU resource lifetime remain unverified.
- Exercise settings migration with real OceanBay profiles. The importer is
  covered by a synthetic source, preservation, and backup test.
- Validate Windows and Linux/Proton launcher, gameplay, saves, and supported
  graphics modes on real systems. Linux hardware is not currently available.
- Compare matched Kelvaroq scenes, performance, and a clean one-hour gameplay
  session on each platform against the agreed release criteria.
- Build and inspect both packages, verify their included licenses, and publish
  only after every gate passes.

Existing Kelvaroq self-update and packaging configuration have not been adapted
for OceanBay's own update service and signing keys. Do not publish packages or
use update flows until they are reviewed. The renamed package and installer
scripts passed basic checks, but a complete distribution has not been built or
tested.
