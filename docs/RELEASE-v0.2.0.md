# VIva v0.2.0 — harness, measurements and pod findings

Second release. The native runtime is unchanged in behaviour: it still maps and
runs the title up to the GDK/DirectStorage boundary and **does not present a
frame**. What this release adds is a complete, documented **test harness** that
runs the title on Linux today, plus the measurements that say exactly where the
limits are.

## What is new since v0.1.0

- **`docs/HARNESS.md`** — the full harness recipe: Proton's Wine +
  vkd3d-proton + DXVK's `dxgi`, without Proton's pressure-vessel runtime, which
  this pod cannot start (user namespaces are denied).
- **`docs/PERF.md`** — a measurement record: frame-time breakdown, every
  configuration lever tried, and which ones did nothing.
- **`scripts/`** — the runtime helpers used for testing:
  - `harness-run.sh` — start the title
  - `harness-measure.sh` — start, reach a scene, report a frame rate
  - `harness-sync-back.sh` — push saves/settings to persistent storage
  - `harness-bench.sh`, `harness-bench-setting.sh`, `harness-bench-options.sh`
    — matched-scene A/B benchmarking
  - `restore-local.sh` — rebuild the local-disk runtime from the persistent copy
- Binaries rebuilt from the same source as v0.1.0.

## What the harness reaches

On an RTX 3090 with a 31-CPU-quota AMD EPYC 7H12 (2-socket):

```
26 fps   38.2 ms/frame   5,017 draws/frame   GPU 74 %
22 fps   45.9 ms/frame   3,861 draws/frame   GPU 53 %
```

Frame time splits roughly: 27-32 ms GPU, 8-11 ms layer submission, ~28 ms title
CPU and synchronisation. The GPU idles about half of every frame.

## What was measured and rejected

Tested with a matched-scene benchmark (draw counts within 1 %):

| Lever | Result |
|---|---|
| Output 4K -> 1920x1080 | helps GPU-bound scenes (VRAM 12.8 -> 10.3 GB) |
| `WINE_CPU_TOPOLOGY=8:1` | no effect (22.0 vs 22.0 fps) |
| `LARP_CORES`, `taskset` to 8 cores | no effect / marginally worse |
| FSR frame generation 2x | worse (14 vs 19-20 fps); generated frames not presented |
| `LARP_WAIT_SPIN_US` | no effect |
| Ray-traced shadows off | no effect |
| `async_compute_enabled` / `transfer_queues_enabled` off | no effect |
| vkd3d-proton upgrade | already latest (v3.2) |

## Environment restrictions found (not configuration)

- **`futex_waitv` is blocked by seccomp** (EPERM), so Wine **fsync cannot work**.
- **esync was removed from Wine 11**; it falls back even with 524,288 file
  descriptors.
- **ntsync needs `/dev/ntsync`** (kernel >= 6.14; the host is 6.8).

The result is `wineserver: using server-side synchronization` — every wait is a
server round-trip, with wineserver at ~26 % of a core.

## Binaries

| File | What |
|---|---|
| `vi-runtime` | maps and runs the title (native bring-up) |
| `larp-tools` | analysis CLI (`inspect`, `shader-info`, `config`) |

## Run

```sh
./vi-runtime /path/to/[Title]/[title].exe
VI_IGNORE_TRAPS=1 ./vi-runtime ...   # bypass the title's debug int3 asserts
```

The game files are **not** included. Supply your own lawful copy.

## Credits / licence

Derived from VIctory and larp/LarpCity, with references from XCL, Darner,
Leonida, VIctory-xmem, WineGDK, ScarlettX and vilauncher. See `CREDITS.md`.
GPL-3.0-or-later; see `LICENSE`.
