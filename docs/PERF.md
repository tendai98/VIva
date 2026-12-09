# Performance notes (test harness, 2025-12-09)

These are measurements of the **test harness** (Proton's Wine + vkd3d-proton +
DXVK's dxgi), not the native runtime. They exist to record what the host can
actually deliver and why.

## Host

| | |
|---|---|
| GPU | NVIDIA RTX 3090, 24 GB, driver 595.112.7 |
| CPU | 2 × AMD EPYC 7H12, 64C/128T each, **2.6 GHz max** |
| Console target | Xbox Series X, 8 × Zen 2 @ 3.6 GHz |
| RAM | 503 GB |

The title is a console build: it is written to use 8 cores at a fixed 3.6 GHz.
This host gives ~9 cores at 2.6 GHz, i.e. about **72 % of the console's clock**
before any translation overhead.

## Baseline, in-world (prison interior)

```
14.0 fps   71.6 ms/frame   ~3,400 draws/frame
GPU ~57 % busy   ~9 of 64 cores saturated   12.4 GB VRAM
```

## What did not help

Every graphics-side change produced the **same frame rate to the decimal**,
which is how the bottleneck was identified as CPU:

| Change | Result |
|---|---|
| Upscaler → DLSS, mode performance (¼ the pixels) | 14.0 fps |
| `object_detail_distance = 0.5`, `grass_lod = 0.5` | 14.0 fps |
| `small_cull_threshold = 4` | 13.0 fps (draws rose) |
| `frame_rate = 30` | 14.0 fps |

## What did help

- **Internal render 3840×2160 → 1920×1080.** The title renders at 4K and
  downscales into a 1080p window, which is 4× wasted GPU work.
  VRAM fell **12.4 GB → 2.4 GB**; frame rate unchanged (CPU-bound).
- **Frame generation 2×** (FSR FG): presents ~2 frames per title frame, so
  ~14 → **~28 presented fps** at unchanged input latency.

## The pipeline cache is the real cost

The layer keeps compiled pipelines as `vkd3d-proton` blobs plus its own
translated-shader tables. Any change to the **upscaler** invalidates the set:
a DLSS run grew the manifest from 60,620 to 83,518 pipelines and re-translated
them at ~230/min, i.e. hours.

Two lessons:

1. **Never change the upscaler casually.** It costs a full re-translation.
2. **Keep the cache off network storage.** `/workspace` on this pod is
   MooseFS (`mfs#eu-cz-1.runpod.net`); ~55,000 small files over it ran at
   ~3.4 pipelines/s. Local disk runs the same cache far faster.

## Layout used for testing

Runtime state lives on local disk; `/workspace` keeps the persistent master.

```
/home/tendai/run/game            title install (local copy)
/home/tendai/run/larp            LarpCity v1.3.0
/home/tendai/run/pfx             Wine prefix (saves live here)
/home/tendai/larp-cache/pipelines  pipeline/shader cache
/workspace/VI/...                persistent master copy
```

`/home/tendai/run/run.sh` starts the title; `/home/tendai/run/sync-back.sh`
copies saves and settings back to `/workspace`.

Measured: local write 2.8 GB/s, `/workspace` sequential read 520 MB/s.

## Thread placement

The layer can bind the title's threads to host cores to mirror the console:

```
LARP_CORES=free   nothing bound (default here: all visible cores are identical)
LARP_CORES=8      console processors 0-7 -> host cores 0-7, one to one
```

On this host cores 0-7 are one socket across two 4-core CCXes, which matches
the Series X's 8 cores across two 4-core complexes. The default leaves the
title's 8 worker threads spread across 16 CCXes, losing shared-L3 locality the
console build assumes.
