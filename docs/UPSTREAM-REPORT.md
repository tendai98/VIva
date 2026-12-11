> Posted upstream: https://github.com/larpcity/larp/issues/5809 (open, labelled linux-proton + windows-nvidia)

# GPU device removal (0x887A0005) at one cutscene — diagnostics build, evidence, and what was excluded

**Build:** LarpCity v1.3.0, Windows FULL, source `release/v1.3.0` @ `f2d29fea`
**Host:** Linux (Ubuntu 24.04 container), GE-Proton 11-17, vkd3d-proton 3.2,
NVIDIA 595.112.7, RTX 3090 24 GB. Wine 11 with server-side synchronisation
(seccomp blocks `futex_waitv`, so fsync is unavailable).

## Symptom

At one specific in-engine cutscene (an aircraft in daylight sky with clouds;
the scene has a HUD, so it is not a Bink movie) the title freezes and then dies:

```
host GPU device removed after 11 submissions sent ahead of 255-258 lists
device removed: 0x887A0005; no debug layer messages
vkd3d-proton: Failed to wait for Vulkan timeline semaphore, vr -4
              (VK_ERROR_DEVICE_LOST)
```

Reproducible: ~10 of 10 attempts without a workaround.

## The GPU trace

`nvidia-smi dmon -s u -d 1` through the crash:

```
normal play   sm 40-55 %   mem 2-3 %
crash         sm 100 %     mem 0 %      held 6-11 s
then          sm 0 %  forever until device removal
```

Saturated compute, no memory traffic, for seconds. Not VRAM (9.8 GB of 23.6 GB
used), not CPU, not a page fault (vkd3d reports none). No Xid is visible: the
container has no readable `/dev/kmsg` and no journald.

## What was excluded

Every one of these reproduced the same 100 % SM burst and the same removal:

- output 4K -> 1080p -> 720p (640x368 internal via FSR)
- `volumetrics_quality=low`, `volumetrics_lighting_quality=low`
- RT shadows off (`rt_directional`, `rt_dynamic`, `rt_local`)
- `LARP_SHADER_REPLACE=0` (all 86 replacements disabled)
- nine compute-heavy passes at low (GI, hair, particles, water sim/waves/
  tessellation, deepsurface, fur, tessellation)
- `bvh_quality=low` + geometry reduction (`object_detail_distance`,
  `small_cull_threshold`, `grass_lod`)
- `LARP_SKIP_BINK=1` + `LARP_SKIP_INTRO=1`
- `LARP_WAIT_SPIN_US=200`
- `LARP_OPT_LIST_REUSE=0`
- `frame_rate=30`
- `LARP_TITLE_WATCHDOG=0`
- LarpCity v1.2.4 and v1.3.1-rc.3 (these do not launch here at all:
  a compute shader `a26a38d61f256901` does not translate, RT stays off, and the
  title stops at `copies back: no readback buffer ... (WaterTarget)`)

`LARP_ONE_QUEUE=1` and `LARP_ALLOW_NO_RT=1` are inert on this host (the first has
no effect at all; the second only applies when the GPU lacks DXR, and this one
has tier 1.1).

## The one thing that avoids it

`LARP_CARD_TIMES=1` avoids the burst entirely: 3 of 3 runs passed the cutscene,
peak SM 89 / 89 / 94 %, zero samples at 95 %+. The cost is layer CPU time in
`preparing` (12-18.6 ms per frame versus 6-9 ms).

That a per-frame timing change removes the stall suggests the bad state is
entered from a timing-sensitive condition rather than a plain infinite loop.
`LARP_WAIT_SPIN_US` and `LARP_OPT_LIST_REUSE=0`, which also perturb timing, do
**not** reproduce the protection.

## Diagnostics build

Built here from source, cross-compiled on Linux:

```
cargo xwin build --target x86_64-pc-windows-msvc \
    --profile diag -p larp --features diagnostics
```

Host prerequisites (each was a separate failure): `cargo-xwin`, the MSVC target,
`--target` passed explicitly, `clang-cl` >= 19 (the MSVC STL rejects older),
`llvm-ar` 19, and `dxc` named by `DXC`.

The loop report works in that build. With the default limit (4096) and
replacements **disabled**, exactly one loop was stopped:

```
WARN loopreport: a translated loop was stopped by the iteration limit
     hash=1f1fbd86759b3da2  loop_at=0x1198
```

With replacements **enabled** (the default), no loop is ever stopped, so the
guard does not see the failing work.

### `1f1fbd86759b3da2` was tested and excluded

That hash is `CS_ProjDecalReduceClassification_Scalarized` (projected decal
classification, one group per 8x8 tile, 128 decals per tile). It appears in the
hung submissions. A diagnostic stub was built from
`shaders/replace/1f1fbd86759b3da2.compute.hlsl`: after reading the tile word it
marks the tile empty and returns, with the rest of `main` left reachable through
a condition that cannot hold for a real tile word, so dxc keeps every view and
the interface stays valid. It was accepted and used (`shader replaced
hash="1f1fbd86759b3da2"`), and the title still crashed at 100 % SM.

So it is not that pass.

## Questions / requests

1. The 4096 iteration guard applies to translated programs. Replacement shaders
   are compiled by dxc and are outside it, so a hang inside one of the 86
   replacements leaves no report. Is there a supported way to instrument
   replacements, or a switch that bounds their loops?
2. Is there a way to attribute a stall to a command list or a pass on the host?
   `LARP_CARD_TIMES` gives CPU-side timing; the GPU-side "ms on the GPU" is 0.0
   in our logs (timing not measured), and breadcrumbs are not compiled into the
   vkd3d-proton build we have.
3. Failing that: the stub technique above is repeatable and could bisect the 86
   replacements in batches. If that is useful, we can run it and report which
   batch changes the behaviour.

Happy to provide the full logs, the diagnostics build recipe, or run any
instrumented build you suggest.
