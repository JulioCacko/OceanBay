# PortWatch test report for OceanBay 0.3.2

**Average FPS** — Not available for the required 4K-output test.
The 0.3.2 UI checks do not supply a new gameplay average.
For reference, the prior 0.3.1 control measured 20.21 rendered FPS, with a 10.36 FPS 1% low, in the completed
60-second Downtown benchmark after a warm-up pass. Series X profile,
native 2560×1440, full textures, no upscaling and no frame generation.
This is one completed run, not a three-run release median or a 4K Lab result.

**Gameplay footage** — No verified gameplay recording is currently published.

**Benchmark screenshots**

- [Downtown, daytime](https://github.com/JulioCacko/OceanBay/releases/download/v0.3.1/game-downtown-day.jpg)
- [Downtown, nighttime](https://github.com/JulioCacko/OceanBay/releases/download/v0.3.1/game-downtown-night.jpg)

The benchmark saved these unedited images at 1920×1080. They are from the
completed native-1440p test and do not meet the Lab's 3840×2160 evidence rule.

**Stability** — The completed Downtown run recorded five rendered-present
intervals above 100 ms, with a worst interval of 134.886 ms. The reported
GPU memory use exceeded the local budget in all 59 samples. GPU device-removal
crashes occurred in other trials. Stable native-1440p 30 FPS, one-hour stability
and Linux/Proton gameplay have not been validated.

A separate 4K-output attempt on 17 December used DLSS Quality, full textures
and frame generation off. The engine accepted 3840×2160 output and reached
the world, but the benchmark remained waiting and the input automation timed out.
The test was stopped without a measured flight. It has no valid average FPS
or qualifying 4K evidence screenshot. Temporary graphics settings were restored.

**Tested hardware** — AMD Ryzen 5 5600X, NVIDIA GeForce RTX 3070 8 GB,
64 GB RAM, Windows, NVIDIA driver 621.47.

See [the benchmark evidence](BASELINE-031.md) for the prior completed trials.
