# Performance notes (test harness)

Measurements of the **test harness** (Proton's Wine + vkd3d-proton + DXVK's
dxgi), not the native runtime.

## Host

| | |
|---|---|
| GPU | NVIDIA RTX 3090, 24 GB, driver 595.112.7 |
| CPU | 2 × AMD EPYC 7H12, but the container is capped at a **31-CPU cgroup quota** |
| Measured boost under load | ~3.28 GHz (not the 2.6 GHz `cpuinfo_max_freq` reports) |
| CPU steal | 0 |
| Console target | Xbox Series X, 8 × Zen 2 @ 3.6 GHz |

## Methodology correction (important)

`settings.ini` is **written by the layer, not read live**. Editing it while the
title runs does nothing; the layer only applies a change it made itself (its
F10 menu) or a value present at start (environment variables win).

An earlier round of tests edited the file live and observed "no change" for
upscaler, LOD, grass and frame-rate cap. Those were **no-ops**, so the
conclusion drawn from them ("the GPU is irrelevant, it is purely CPU-bound")
was wrong. Only these were real measurements:

- environment variables at launch,
- a restart after editing the file,
- runtime thread-affinity changes via `taskset`.

## Real numbers, gameplay (stable scenes)

```
~19-20 fps   50-54 ms/frame   ~5,400-5,800 draws/frame
GPU 60-78 % busy   10-11 GB VRAM   ~13 CPU cores (title-main)
```

Rendering configuration at the time: output 1920×1080, the title's own FSR
context at **960×544** internal (max_render=960x544, max_upscale=1920x1080).

Neither side is saturated: GPU ~70 %, CPU ~13 of a 31-core quota. That pattern
means the frame is a dependency chain — CPU submit → GPU → fence — and the
cost is latency and synchronisation, not raw throughput.

At 4K output the GPU reached 92-99 % and became the limit; at 1080p it drops to
~70 % and the CPU side matters again. **The bottleneck is scene-dependent.**

## Thread placement: tested, no gain

`LARP_CORES` only accepts `free`. Every numeric value (`8`, `7`, `0-7`,
`0,1,...,7`) falls through to:

```
thread placement: the host's cores are all alike to the process; nothing is bound
```

The layer wants heterogeneous cores (performance/efficiency classes) so it can
pick the "better" ones; a uniform EPYC gives it nothing to choose.

Tested the underlying idea directly instead — `taskset` on all 152 threads at
runtime, no restart:

| Affinity | fps | ms/frame | draws |
|---|---|---|---|
| All 64 CPUs | 13 | 79.1 | 3,752 (transitional scene) |
| **Cores 0-7** | **18** | **55.3** | **5,837** |
| Released to 0-63 | 19 | 52.1 | 5,841 |

Same scene at 5,837 vs 5,841 draws: pinning to 8 cores is **not faster**, it is
marginally slower. The shared-L3 / CCX-locality theory does not hold here.

## Startup cost

Each start verifies the pipeline set: `made=83,675 ... skipped_with_blob=79,150`.
That takes **~10 minutes** on this host regardless of whether the cache is on
local disk or in RAM (`/dev/shm`), so it is CPU work in the layer, not I/O.
Keeping the cache in RAM did not change it.

Practical consequence: **restarts are expensive**. Prefer runtime changes, and
never kill the process during a compile — unflushed pipeline blobs are lost and
the work is repeated.

## Frame generation

FSR frame generation is available without changing the upscaler (the title
already runs a FidelityFX context), reported as:

```
frame generation by FSR available: at most 1 generated to each frame (2x)
frame generation off at the start; changed in the layer's menu, made at the first present it is on for
```

It is not applied by editing `settings.ini` live; use `LARP_FRAME_GENERATION=2x`
at launch.
