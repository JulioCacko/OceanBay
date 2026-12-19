# Rewrite release status

## OceanBay 0.3.4

[Release notes](../releases/0.3.4.md) cover Windows setup, portable use and
the experimental Proton package. The stable update sequence is 4. See
the release's verification.json for checks on the shipped files.
Gameplay, Linux/Proton, one-hour stability, telemetry overhead and
end-to-end rollback remain unverified. No performance increase is claimed.

## OceanBay 0.3.3 binary packages

The release now includes `OceanBaySetup-0.3.3.exe`, the Windows portable ZIP
and an experimental Proton package. Engine and CLI report 0.3.3; desktop and
installer resources report 0.3.3.0. The binaries were built from source commit
`1315a9a4`; subsequent documentation changes do not alter their source code.

The stable update manifest uses OceanBay-owned hybrid keys and sequence 3.
Both the 0.3.2 and 0.3.3 desktop verifiers accepted it and rejected a tampered
payload. Six targeted launcher suites, portable relocation, five Python tests
and ZIP integrity checks passed. `verification.json` on the release records
checks and binary hashes. The installer has no Authenticode certificate.

These are build, packaging and update-integrity checks. They do not establish
new gameplay performance or close one-hour stability, complete achievement
parity, end-to-end update/rollback or Linux/Proton gameplay acceptance.
The earlier benchmark results describe their recorded test builds, not a
new acceptance run of these packages. See [release notes](../releases/0.3.3.md).

## Public presentation cleanup

Public descriptions and promotional media are being neutralized after verified
recovery backups. Original publication counts below describe the initial release.
Private performance work is unreleased and does not change historical results.

## OceanBay 0.3.2

[OceanBay 0.3.2](https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.2)
was published on 17 December 2026 as the latest non-prerelease release.
The tag points to `dfaa58b0e98583e9e8c89139aee7ee89f93918c3`.
All 21 uploaded asset digests matched the local artifacts. The signed stable
manifest uses OceanBay-owned keys and sequence 2. Both released 0.3.1 and
0.3.2 CLIs fetched the exact published manifest; both desktop verifiers
accepted it and rejected a tampered copy. The final engine SHA-256 is
`b1570677aa350f993d790547ee9f24606df6352c93e42020c495b1646bbeb6a8`.
The supplied achievement sound is embedded in that engine. Extracted portable
storage, sound preference, credits, update policy and motion checks pass.
23 Python tests and five achievement-progress tests pass. This does not close
the gameplay, full achievement-presentation or Linux gates below.

The owner approved publishing the design correction as 0.3.2 after verification.
This update combines the earlier OceanBay game-focused layout with the newer
runtime, graphics controls, preparation, migration, diagnostics and updater.
Public previews use a neutral installed-title placeholder and OceanBay-owned branding.
Mona Sans, rounded panels and the approved OceanBay Baylink mark complete the identity
update. The owner-supplied achievement sound is connected to committed local
unlocks with a saved on/off setting. See [the design notes](OCEANBAY-IDENTITY.md)
and [achievement and animation verification](ACHIEVEMENTS-ANIMATION-032.md).

Gameplay performance, one-hour stability, complete achievement parity and
Linux/Proton gameplay validation remain outstanding. The 0.3.1 benchmark
figures are historical reference measurements. No 0.3.2 gameplay performance
improvement or qualifying 4K result is claimed. The signed stable feed for
0.3.2 uses sequence 2 and the existing OceanBay public key.

## Published 0.3.1 history

[OceanBay 0.3.1](https://github.com/JulioCacko/OceanBay/releases/tag/v0.3.1)
was published on 17 December 2026 as the latest non-prerelease release.
The release tag points to commit
`525d37246c46d52fd1e7eafd3a3bd343cdbba709`.
Windows installer, portable Windows ZIP, experimental Proton ZIP, source,
SHA-256 hashes, detached package signatures and the signed stable manifest
are available. All nine original uploaded asset hashes matched local files.
The packaged CLI fetched the exact published stable manifest after publication.
The installer does not have an Authenticode certificate.

On 17 December 2026 the owner authorized shipping the current implementation
as stable OceanBay 0.3.1. That instruction supersedes the earlier publication
hold below. The performance, stability and platform gaps remain open and are
disclosed in the release notes. No claim of stable native-1440p 30 FPS is made.

The release uses the preceding engine build
`2a3578022f55a6dd794b3e404f7b31dcf41ddd80863a6d4de5870616b8676b58`.
The unverified whole-heap cleanup change was withdrawn from release source.
Launcher and overlay use OceanBay identity. Original copyright notices and
prior installation names needed for migration are retained.

Outstanding validation from the original release plan:

- Review remaining OceanBay product names and upstream guides. The launcher,
  engine, installer, application-data paths, and installer identity have been
  rebranded; upstream copyright and license notices are retained. Review all
  third-party distribution terms before packaging.
- Validate the MVFG and DittoSR integrations against actual gameplay and the
  DittoSR runtime. MVFG shader compilation and generator selection pass; visual
  quality, frame pacing, and GPU resource lifetime remain unverified.
- Exercise automatic and manual migration from OceanBay, Kelvaroq, Clancy,
  and larp-more-better. Preserve originals. If existing achievements are
  corrupt or incompatible, explain the problem and wait for explicit approval
  to import saves without achievements. Verify cancellation writes nothing.
- Validate Windows and Linux/Proton launcher, gameplay, saves, and supported
  graphics modes on real systems. Linux hardware is not currently available.
- Compare matched scenes against Kelvaroq on the same PC using the
  [Series X visual checks](CONSOLE-REFERENCE.md). Measure performance
  and a clean one-hour gameplay session on each platform against the agreed
  release criteria.
- Independently test and sign the Windows x64 installer, portable Windows ZIP,
  and Linux/Proton distribution. Each needs three complete benchmark runs,
  a clean one-hour session, migration, achievements, overlay, updates and
  both rollback paths. Verify ZIP relocation preserves local player data.
  The original hold pending a trusted Linux tester and both Windows packages
  was superseded by the owner's instruction to publish the current build.
  Platform and gameplay verification remain outstanding.

The desktop launches the Rust CLI to fetch stable.json from GitHub Releases.
The launcher embeds OceanBay's hybrid public key. The release script stores
the private key outside the repository under Windows user encryption.
Startup checks offer manual installation. The helper verifies the signed
file list before replacement and checks the installed bytes before restart.
Exercise the full flow with signed packages, including damaged downloads,
rejected versions, failed startup and manual rollback, before publication.
Publication status is recorded on the GitHub release.

The [untouched baseline](BASELINE-031.md) missed the city performance target.
The published build still needs a matched three-run comparison.

## Known verification gaps

- The pinned Virage benchmark DLL still exports an upstream callback name.
  Use the original DLL for the private comparison. Verify a compatible
  rebranded dependency and its distribution terms before public packaging.
- The 0.3.4 gallery maps all 54 service IDs. In-game unlocks and localized
  notifications still require complete gameplay verification.
- The source snapshot references missing storage test modules in unit-test
  builds. The separate `achievement_progress` integration suite exercises
  progress persistence, malformed input and profile isolation. Restore the
  missing test sources before claiming full engine test coverage.
