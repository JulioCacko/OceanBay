# Mandy integration checks

Run on Windows from the engine directory:

```powershell
cargo test --offline --locked --manifest-path tools/mandy-check/Cargo.toml
cargo run --offline --locked --manifest-path tools/mandy-check/Cargo.toml -- --gpu
# On the known NVIDIA wave32 test machine, with a private raw shader corpus:
cargo run --offline --locked --manifest-path tools/mandy-check/Cargo.toml -- --gpu --nvidia-wave32 --visual-corpus C:/path/to/created-shaders.bin
```

The storage tests include the production cache modules. They cover RAM budgets,
eviction, source identity, concurrent pressure release, persistent CRC checks,
torn-tail recovery and disk-space admission. Disk tests use synthetic temporary
files and an injected unavailable-volume reading; they never read game files
or player saves. Production integration is checked separately by building the
engine, including its diagnostics feature.

The audio tests exercise real Windows threads, retained object identity,
successful and failed priority requests, last-error preservation and a deferring
operation callback. Archive recovery tests cover missing checksum bytes,
corruption, exact destination sizes, bounds and failed/partial rereads. Neither
test family reads player data.

The executable compares the actual generated shader IR with the previous
legacy-product and median contracts. Special values include signed zeros,
NaNs, infinities and subnormals. With `--gpu`, a hardware D3D12 device and the
Windows SDK DXIL validator must accept baseline and candidate kernels. A failed
or unavailable validator is an error, not a skipped success. Decal guard checks
also execute the emitted IR against the specified finite-domain behavior.
The optional private corpus check requires both exact decal hashes to be present,
validates their DXIL and creates their compute pipelines. `--nvidia-wave32`
explicitly selects that known host configuration; it must not be used as an
automatic GPU detector or as AMD/Intel validation.

This focused harness avoids enabling unrelated unit-test modules whose source
files are absent from the supplied foundation. It does not disable those tests
or replace a complete shader-corpus proof, GPU execution equivalence, visual
comparison or gameplay benchmarks. Passing checks do not establish an FPS gain.
