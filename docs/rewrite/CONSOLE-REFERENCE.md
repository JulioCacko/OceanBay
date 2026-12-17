# Console visual checks for OceanBay 0.3.1

Use the third panel (Series X) of each comparison supplied on 16 December
2026. The accompanying article describes a 1440p internal image, temporal
anti-aliasing, ray-traced diffuse global illumination and reflections, and
shadow maps with variable penumbra. These are supplied reference descriptions.
The stills alone cannot establish render resolution, ray tracing, or timing.

Keep the agreed PC test at native 2560×1440, 1:1 scale, full texture detail,
and Series X settings. Verify actual internal dimensions and TAA state in
the running build. A 4K presentation, PS5 Pro reconstruction, or lower
Series S detail would change the comparison. Do not lower crowd density,
traffic, draw distance, lighting, or texture detail to meet a timing target.

| Supplied scene | Inspect in matched stills | Inspect in motion |
| --- | --- | --- |
| Boat approaching a bridge | Water highlights, wake, hull edges, distant trees and bridge supports | Look for trails behind the boat, unstable reflections, or missing shoreline detail. |
| Pickup on a road | Thin power lines, poles, road markings, vehicle paint and foliage | Watch wires for breakup, shadows for flicker, and traffic and trees for abrupt changes in detail. |
| Green doorway | Indirect light, character shadow shape, softness at different distances, and prompt clarity | Move past the wall and check contact shadows, light leaks, and ghosting around the prompt. |
| Yard beside a raised boat | Grass, gravel, flowers, bin edges and detail in the shaded area | Approach and turn slowly. Look for delayed textures, abrupt grass transitions and unstable shadow edges. |

## Capture procedure

1. Match the original test.46 build and candidate by save, camera, route,
   weather, time of day, resolution and graphics settings. Log unavoidable
   differences in traffic, weather or camera position. The supplied panels
   differ in framing and weather, so raw pixel differences are misleading.
2. Compare with frame generation off first. Repeat in 2× mode for temporal
   artifacts. Keep screenshots and recordings outside the source tree.
   Record the build, driver, settings, timestamp, scene and observed difference.
3. Include heavy road traversal and an airport crowd as stress cases. Inspect
   audio continuity alongside frame timing. Use the five-minute warmed city
   drive to assess the 30 rendered / 60 displayed FPS goal. Require at least
   99% of rendered intervals at or below 40 ms and none above 100 ms.
   Report display refresh and VRR state separately. A smooth display cannot
   establish that the engine met its rendered-frame target.
4. Record each comparison as passed, failed or untested. Keep unmatched
   scenes open. Automated flyovers cannot establish full visual parity.

## Measuring the city drive

Start a separate presents.csv on a rendered frame after warm-up. Drive for
at least 300 seconds on the same route without menus or loading transitions.
Run `python scripts/city_pacing.py presents.csv` on the native capture.
Repeat with `--frame-generation` on the 2× capture. Keep both raw files.
The script measures through the first rendered frame at or beyond five
minutes. It requires a single swap chain and a monotonic clock. Generated
frames contribute only to presented FPS. Check display delivery separately
because a submitted frame may never reach the display.
