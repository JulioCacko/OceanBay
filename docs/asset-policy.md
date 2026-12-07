# Asset policy

The repository holds small text files written for this project. `cargo xtask policy`
enforces it: an allowlist of file types, a 704 KiB size limit, no game file formats,
no data smuggled into text. Nothing from the game's archives is committed.

## Exceptions

Each one is listed in `xtask/src/policy.rs` with its reason.

| Path | Why |
|---|---|
| `crates/ocean-bay-formats/src/bcpack-tables.bin` | The BCPack format's constant tables. Nothing decodes without them and they cannot be derived. |
| `shaders/` | Replacement shaders the layer needs to start. Allowed because the repository is private; remove the folder before making it public. |
| `docs/images/` | Screenshots for the README. |
| `assets/achievements/` | The achievements' table, their pictures and the sheet the toast draws from. |
| `assets/brand/` | The project's own icon and art, from a picture the owner supplied. Nothing of the game's. |
