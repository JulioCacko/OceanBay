# Mandy integration checks

Run on Windows from the engine directory:

```powershell
cargo test --offline --locked --manifest-path tools/mandy-check/Cargo.toml
cargo run --offline --locked --manifest-path tools/mandy-check/Cargo.toml -- --gpu
```

The storage tests include the production cache modules. They cover RAM budgets,
eviction, source identity, concurrent pressure release, persistent CRC checks,
torn-tail recovery and disk-space admission. Disk tests use synthetic temporary
files and an injected unavailable-volume reading; they never read game files
or player saves. Production integration is checked separately by building the
engine, including its diagnostics feature.

The executable compares the actual generated shader IR with the previous
legacy-product and median contracts. Special values include signed zeros,
NaNs, infinities and subnormals. With `--gpu`, a hardware D3D12 device and the
Windows SDK DXIL validator must accept baseline and candidate kernels. A failed
or unavailable validator is an error, not a skipped success.

This focused harness avoids enabling unrelated unit-test modules whose source
files are absent from the supplied foundation. It does not disable those tests
or replace a complete shader-corpus proof, GPU execution equivalence, visual
comparison or gameplay benchmarks. Passing checks do not establish an FPS gain.
