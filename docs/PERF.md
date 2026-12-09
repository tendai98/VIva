# Performance notes (test harness)

Measurements of the **test harness** (Proton's Wine + vkd3d-proton + DXVK's
dxgi), not the native runtime.

## Host

| | |
|---|---|
| GPU | NVIDIA RTX 3090, 24 GB, driver 595.112.7 |
| CPU | 2 × AMD EPYC 7H12, container capped at a **31-CPU cgroup quota** |
| Measured boost under load | ~3.28 GHz (not the 2.6 GHz `cpuinfo_max_freq` reports) |
| CPU steal | 0 |
| Console target | Xbox Series X, 8 × Zen 2 @ 3.6 GHz |

## Methodology corrections (read this first)

1. **`settings.ini` is written by the layer, not read live.** Editing it while
   the title runs does nothing. A value only takes effect if it was present at
   start, or if the layer's own menu wrote it. Environment variables win over
   the file.
   An early round of tests edited the file live and observed "no change" for
   upscaler, LOD, grass and frame-rate cap. Those were **no-ops**, and the
   conclusion drawn from them ("purely CPU-bound, the GPU is irrelevant") was
   wrong. Only env-at-launch, restart-after-edit, and runtime `taskset` results
   below are real.
2. **Killing the process during a compile loses unflushed pipeline blobs**, so
   the work is repeated next start. Never kill mid-compile.

## Where the frame time goes

Stable gameplay, `LARP_GPU_TIMING=1`:

```
frame            69.4 ms
  on the GPU     27-32 ms
  preparing       8-11 ms
  unaccounted    ~28 ms   (title CPU + submission + synchronisation)
```

**The GPU is idle roughly half of every frame.** Neither side saturates: GPU
32-78 % depending on scene, CPU ~13 cores of a 31-core quota. The frame is a
dependency chain — CPU submit, GPU work, fence, next frame — and the cost is
latency and synchronisation, not raw throughput.

Resulting rates: **14-20 fps**, scene-dependent (14 fps in dense interiors,
19-20 fps in lighter scenes).

Rendering configuration: output 1920×1080, the title's own FSR context at
**960×544** internal (`max_render=960x544 max_upscale=1920x1080`).

## Levers tested

| Lever | Result |
|---|---|
| Output 4K → 1920×1080 | **Helps GPU-bound scenes** (VRAM 12.8 → 10.3 GB; GPU 92-99 % → 32-78 %) |
| Upscaler | Already at 960×544 internal via the title's own FSR |
| `LARP_CORES` / core pinning | **No gain** (see below) |
| FSR frame generation 2× | **No gain**, slightly worse (see below) |
| `LARP_WAIT_SPIN_US` | **No gain** (see below) |
| Ray-traced shadows off | **No gain** (see below) |

### Thread placement

`LARP_CORES` only accepts `free`. Every numeric value (`8`, `7`, `0-7`,
`0,1,...,7`) falls through to:

```
thread placement: the host's cores are all alike to the process; nothing is bound
```

The layer wants heterogeneous cores (performance/efficiency classes) so it can
pick the "better" ones; a uniform EPYC gives it nothing to choose.

Tested the idea directly instead — `taskset` on all 152 threads at runtime:

| Affinity | fps | ms/frame | draws |
|---|---|---|---|
| All 64 CPUs | 13 | 79.1 | 3,752 *(transitional)* |
| **Cores 0-7** | **18** | **55.3** | **5,837** |
| Released to 0-63 | 19 | 52.1 | 5,841 |

Same scene, 5,837 vs 5,841 draws: pinning to 8 cores is **not faster**. The
shared-L3 / CCX-locality theory does not hold here.

### Frame generation

FSR FG is available without changing the upscaler (the title already runs a
FidelityFX context):

```
frame generation by FSR available: at most 1 generated to each frame (2x)
FSR frame generation: context made picture=1920x1080 render=960x544
```

It initialises but does not add presented frames:

| Config | presented |
|---|---|
| FG off | 19-20 fps |
| FG 2× on | 13-14 fps |

Median present interval stayed 58-75 ms instead of halving. Net negative;
reverted.

### Wait polling

```
LARP_WAIT_SPIN_US was clamped requested_us=2000 max_us=200
opt-in title wait polling enabled ... spin_us=200
```

Frame time unchanged: 69.4 ms with polling vs 69.7 ms without.

### Ray-traced shadows

`rt_dynamic_shadows`, `rt_directional_shadows`, `rt_local_shadows` all `off`:
14 fps / 69.1 ms vs 14 fps / 69.7 ms. No effect, so RT was restored.

## Startup cost

Each start verifies the pipeline set:
`made=83,675 ... skipped_with_blob=79,150`. Observed **130 s to ~10 min**,
varying with what was left unflushed. Keeping the cache in RAM (`/dev/shm`)
did not help — it is CPU work inside the layer, not I/O.

## Conclusion

On this host the harness lands at **14-20 fps**. The limit is the cost of
translating a console title's per-frame CPU submission through Wine and
vkd3d-proton while the GPU waits. No configuration lever tested moves it,
because none of them address that serialisation.

Meaningful gains need either a CPU with higher single-thread throughput and
lower memory latency, or the native runtime, which removes the translation
layer entirely.

## Pod restrictions (not configuration)

Two container restrictions cap what is achievable here. Both are security
policy on the host, not settings:

1. **`futex_waitv` is blocked by seccomp** — verified directly:

   ```
   futex_waitv -> -1 errno=1 (Operation not permitted)
   ```

   This is the syscall Wine needs for **fsync**. It cannot be worked around, so
   Wine falls back to `wineserver: using server-side synchronization.` and
   wineserver runs at ~26 % of a core servicing the title's ~60 threads.

2. **Unprivileged user namespaces are denied**, so Proton's pressure-vessel
   runtime cannot start (`bwrap: No permissions to create a new namespace`).
   The harness therefore runs Proton's own `wine` binary directly.

Also relevant: a **31-CPU cgroup quota** and `/workspace` on MooseFS.

### What transfers to a normal Linux PC

Pod-specific and would improve: fsync working, no CPU quota, a desktop CPU at
higher clocks with lower memory latency, local storage, no VM passthrough.

Not pod-specific and would remain: vkd3d-proton's per-draw translation
(3,400-5,800 draws/frame), Wine's D3D12/DXGI layer, the title's own engine
CPU cost, and the GPU's 27-32 ms per frame.

## Later results (matched-scene benchmark)

With a benchmark that samples only at a stable draw count (so runs measure the
same scene), and with the pipeline cache fully warmed:

```
26 fps   38.2 ms/frame   5,017 draws   GPU 74 %
22 fps   45.9 ms/frame   3,861 draws   GPU 53 %
```

Earlier readings of 13-14 fps were taken **while background pipeline compiles
were still consuming cores**, which is why they were so much lower. The title
settles at 22-26 fps once the cache is warm.

### Thread topology: tested, no effect

With draw counts matched to within 1 %:

| Config | fps | ms | draws |
|---|---|---|---|
| baseline | 22.0 | 45.9 | 3,861 |
| `WINE_CPU_TOPOLOGY=8:1` | 22.0 | 44.8 | 3,830 |

Identical. The apparent gain in earlier runs was scene variation.

### Sync: all three routes are unavailable

| Mechanism | Blocker |
|---|---|
| fsync | needs `futex_waitv`; seccomp returns EPERM |
| esync | removed from Wine 11; falls back even with 524,288 fds |
| ntsync | needs `/dev/ntsync`; needs kernel >= 6.14, host is 6.8 |

So `wineserver: using server-side synchronization` is unavoidable on this pod.

## Driving input (important for automation)

Synthetic X events do **not** reach the title. `xdotool key` with Return, Space
and F7 all produced no response, with the game window focused and confirmed as
the X input focus; only a real mouse click registered (it gave focus). This is
why every scripted attempt to advance past the account picker failed.

The layer provides its own mechanism: **`LARP_INPUT_SCRIPT`**, which plays a
script on **a virtual pad in slot 0** ("played on pad slot 0, which is connected
from now on"). Its grammar, from the binary's own messages, uses steps named
`press`, `down`, `up`, `stick` and `trigger`, timestamps as `<seconds>s` or
`f<frame>`, and `l`/`r` for one axis. Errors are reported per token.

So automation must drive the pad, not the keyboard. Benchmarking that needs to
get past the account picker should use `LARP_INPUT_SCRIPT`, not `xdotool`.

## VNC and the network link

The pod maps exactly three ports: **40052** (SSH), **40054** (VNC) and
**40058** (noVNC). Every other port times out and mappings cannot be added on a
managed cloud pod. That rules out **Sunshine/Moonlight**, which needs UDP
47998-48000 plus TCP 47984/47989/48010, even though the RTX 3090 has NVENC
(`h264_nvenc`, `hevc_nvenc`, `av1_nvenc` all present).

Consequences for a poor link:

- **noVNC is the worst option**: it re-encodes TigerVNC updates as browser JPEG
  and carries them over WebSocket, so there are two lossy hops plus browser
  decode. A native client is much cheaper.
- Native client settings that matter: VNC, quality "Poor (fastest)", **16 bpp**
  colour, compression 1, clipboard/file transfer off. 16 bpp alone roughly
  halves the bytes.
- The desktop is 1920x1080 and the game window 1864x1019. Running the title at
  1280x720 with a matching display cuts the pixels VNC must encode by ~2.2x and
  GPU work by ~2x.
- At ~200 ms RTT, latency dominates regardless of frame rate: 24 fps cannot feel
  smooth. Lower resolution and a native 16 bpp client are the only real levers.

## Additional levers tested (matched scenes)

| Lever | fps | ms | draws | Verdict |
|---|---|---|---|---|
| baseline | 22.0 | 45.9 | 3,861 | - |
| `WINE_CPU_TOPOLOGY=8:1` | 22.0 | 44.8 | 3,830 | no gain |
| `async_compute_enabled` + `transfer_queues_enabled` off | 21.0 | 47.4 | 3,896 | no gain |

`frame_rate = 30` was not measured: the run sampled the menu (11 draws) instead
of a scene, so the result is invalid and needs repeating with a stricter scene
check.

## On the "crash" at gameplay handover

Reported twice, but no evidence of a crash was found:

- `crashes.log` unchanged since 09:44 (before the DXGI/vkd3d pairing was fixed)
- no crash dump in the following hours
- no page fault, unhandled exception, device-lost or `0x887A0005` in any log
- logs end mid-frame, which is what `SIGKILL` looks like

The benchmark kills and relaunches the title between runs, and the kill falls
roughly 50 s after the first cutscene starts - which is near the handover. That
is the most likely explanation, but it has not been disproven: it needs one run
with a person in control and nothing scripted touching the process.
