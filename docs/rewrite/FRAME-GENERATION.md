# Experimental frame generation

The staged engine includes MVFG and DittoSR frame-generation paths adapted from
Clancy. Both require the layer's upscaler dispatch to provide depth and motion
vectors. Select them under Frame generator; frame generation remains off by
default. MVFG offers 2x through 6x. DittoSR offers 2x.

DittoSR is optional and is not distributed here. Install its compatible
FidelityFX API runtime in `native/dittosr/` beside the engine, including
`amd_fidelityfx_dx12.dll` and its own dependencies. Alternatively set
`OCEANBAY_DITTOSR_PATH` to its directory. Enable `frame_gen=1` in its
`dittosr.ini`. Do not replace the AMD FidelityFX files in `native/fsr/`.

These paths have not passed game, image-quality, pacing, or stability tests.
Generated frames do not increase the game's underlying input update rate.
