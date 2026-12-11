# Crashes and GPU device removal

## `0x887A0005` — DXGI_ERROR_DEVICE_REMOVED

Observed on 2026-12-10 while walking into a room with strong light shafts,
after visible pixel glitching and light that brightened and dimmed.

```
ERROR host: landing at the removal, submission 2513563 (graphics queue, fence
      3072931), list 28 (29 of 32 as they run): pipelines {"[compute 01e00844d8ae6819]", ...}
ERROR host: device removal: the submitting thread was between submissions
      (11 submissions started and not finished), of 0 lists, for 10976.5 ms
ERROR host: host GPU device removed after 11 submissions sent ahead of 255 lists;
      device removed: 0x887A0005
```

This is a **GPU hang that the driver eventually resets**, not an application
exception. LarpCity's own crash handler did not fire, which is why no new entry
appeared in `crashes.log`.

### What the numbers say

| Observation | Meaning |
|---|---|
| Frame rate decays 30 -> 26 -> **15.5 fps** over the 12 s before removal | a pass is getting progressively slower, then stops |
| Submitting thread idle **10,976 ms** between submissions | the queue never completes |
| 11 submissions in flight, 255 lists ahead | work piled up behind the stalled pass |
| VRAM **11.0 GB of 22.9 GB** | not memory exhaustion |
| RT positions pool created at **512 MB** | pool exists; not a creation failure |

Most likely a translated shader (or the ray-tracing path) running away — the
glitching before the hang is consistent with the light/RT pass producing
garbage, then never terminating.

## Mitigations applied

1. **TDR delay raised**, which the layer itself recommends ("raise TdrDelay to
   give slow frames room"), in the Wine prefix:

   ```
   HKLM\System\CurrentControlSet\Control\GraphicsDrivers
     TdrLevel = 3      (reset the device, do not freeze)
     TdrDelay = 60     (60 s instead of the default 2 s)
   ```

2. **More ray-tracing position memory** at launch:

   ```sh
   ./run.sh LARP_RT_POSITIONS_MB=2048      # default is 512
   ```

3. `nvapi64.dll` copied from Proton into the prefix, so NVAPI is at least
   present.

## `nv-profile` cannot work here

LarpCity's README suggests `larp.exe nv-profile --mb 2048` to avoid
`0x887A0005`. It cannot be applied on this host:

- the layer **masks the GPU** (`vendor 0x1002`) to present as Xbox hardware, so
  `NvAPI_Initialize` fails with `-6` ("no NVIDIA card in use?");
- more fundamentally, that setting is a **Windows D3D12 driver** heap. Under
  vkd3d-proton there is no D3D12 driver to configure, so the setting would not
  reach the Linux driver even if NVAPI initialised.

## How to capture the real fault

The layer states that vkd3d-proton reports the underlying fault with:

```sh
VKD3D_CONFIG=dxr,fault VKD3D_DEBUG=err
```

Worth trying on a reproduction. Note it may change the pipeline-cache key,
which would trigger a re-verification of the pipeline set, so it is a deliberate
cost.

`LARP_SHADER_LOOP_LIMIT` (diagnostics builds) can also test whether an
unbounded translated loop is the cause: the default limit is 2^20 iterations
per lane; a much lower value would show up as a visual defect instead of a hang.

## Environment note

The GPU hang is plausible on this pod specifically because the driver is under a
container with no TDR semantics of its own, and Wine's device-lost path is what
surfaces it. A desktop may present the same content differently.

## Regression: installing `nvapi64.dll` disables ray tracing

Installing Proton's `nvapi64.dll` into the prefix (`system32` and beside
`larp.exe`) **breaks the title at launch**:

```
WARN  host ray tracing: off, the title's build, rehydrate and copy calls make
      no structures, and the dispatches of the programs translated with host queries ...
ERROR copies back: no readback buffer for a texture the CPU reads by address
      (WaterTarget): no host copy of the texture; stopping
```

With `nvapi64.dll` present the layer reports **host ray tracing off**, the
title's ray-tracing structures are never made, and the CPU readback of
`WaterTarget` therefore has no host copy. This is the same failure mode the
plain-Wine attempts hit at the very start of the project.

Removing the file restores `host ray tracing: on ... tier=1.1` and the title
launches normally. **Do not install `nvapi64.dll`.** The launcher no longer
does.

The TDR registry values were reverted at the same time for the same reason:
they were applied together with the NVAPI change, so their effect cannot be
separated, and a working launch matters more than an unproven mitigation.

## Crash hunt: full test matrix (2026-12-10)

Deterministic repro: the plane-in-the-sky daylight cutscene (clouds). Every
attempt produced the same signature.

```
host GPU device removed: 0x887A0005, 11 submissions sent ahead of 255-257 lists
preceded by a ~20 s stall: "no frame begun for 20 s", threads in CardWait/LineWait
fps decay immediately before: 24 -> 24 -> 21 -> 17.5, then loss
vkd3d-proton: "Failed to wait for Vulkan timeline semaphore, vr -4"
              (vr -4 = VK_ERROR_DEVICE_LOST)
no vkd3d fault report -> a hang, not a bad memory access
no Xid visible (container has no /dev/kmsg, no journald)
```

### What was tried, and what happened

| Configuration | Result |
|---|---|
| Baseline (1080p output, RT default, volumetrics default) | crash |
| `volumetrics_quality = low`, `volumetrics_lighting_quality = low` | crash |
| RT shadows off (`rt_directional`, `rt_dynamic`, `rt_local`) | crash (and passed this scene on one earlier run — intermittent) |
| 1280x720 output (640x368 internal via FSR), RT shadows off, volumetrics low, `stream_budget = 2000`, RT pool 1024 MB | crash |
| `LARP_SHADER_REPLACE=0` (all 86 replacements disabled) | crash |
| `LARP_ALLOW_NO_RT=1` | no effect: only honoured when the GPU lacks DXR |

### What is ruled out

- **Raw GPU cost.** It still crashed at 640x368 with the GPU almost idle
  (9.6-9.8 GB of 23.6 GB VRAM, card well under its limits).
- **Ray-traced shadows**, **volumetrics**, **the layer's replacement shaders**.
- **VRAM exhaustion** (never above ~9.8 GB of 23.6 GB).
- **Hardware fault** (no Xid, GPU healthy at 36 C, no retired pages).
- **An invalid GPU access** (vkd3d reported no fault, only device loss after a
  stall).

### What that leaves

A hang that is *resolution-independent* and *intermittent*, always preceded by
the same progressive slowdown. That profile fits a compute pass that fails to
terminate — most likely in the translation of the title's own shaders, not in
any layer feature that can be switched off.

`LARP_ALLOW_NO_RT` cannot force RT off on a DXR-capable GPU, so the ray-tracing
path cannot be excluded this way. The layer offers no other switch.

### Next steps, in order of value

1. **Run it on a real desktop.** Same vkd3d-proton, same translation, but fsync
   works, no CPU quota, and a much faster core — different timing. If it does
   not hang there, the pod was the trigger. If it does, the translation is
   confirmed as the cause. This is the only test that separates the two, and it
   costs one command with the v0.4.0 package.
2. **`LARP_SHADER_LOOP_LIMIT` + `LARP_LOOP_REPORT`** (diagnostics build): caps
   translated loops and reports which shader hits the cap. This names the guilty
   shader instead of guessing. It changes shader translation, so the whole shader
   cache rebuilds once (roughly an hour).
3. Report upstream to larp/LarpCity with this log and the reproduction.

## Final diagnosis (2026-12-10, exhaustive sweep)

### The GPU evidence that settled it

`nvidia-smi dmon` running through the crash:

```
09:31:43-49   sm 100%  mem 0%    (6 s, first burst)
09:31:57      sm 100%  mem 8%    (second burst)
09:46:42-52   sm 100%  mem 0%    (11 s, ending exactly at device-lost)
```

Normal play is ~40-55% SM. The GPU jumps to **100% SM with ~0% memory** and
stays there for 6-11 seconds, then goes idle and is never recovered; the driver
reports `0x887A0005` / `VK_ERROR_DEVICE_LOST`.

Saturated compute with no memory traffic, for a period that does not shorten
when the workload is reduced, is the signature of a **shader that does not
terminate** — not a heavy pass, not a deadlock, not memory pressure.

### Switches that are compiled out of this build

These produced no effect and no log line in the release build, which tells us
the required feature is not enabled in it:

| Switch | Evidence |
|---|---|
| `LARP_SHADER_LOOP_LIMIT` | no "translated loops stop sooner"; 0 shaders re-translated |
| `LARP_LOOP_REPORT` | no report, no key change |
| `LARP_HOST_FLOAT` | no "NVIDIA float forms enabled" at device creation |
| `VKD3D_CONFIG=breadcrumbs` | no checkpoint/shader-hash output on loss (build lacks `VKD3D_ENABLE_BREADCRUMBS`) |

`LARP_ALLOW_NO_RT=1` is also inert on this host: it is only honoured when the
GPU lacks DXR, and a 3090 has tier 1.1. The layer offers **no way to force RT
off**.

### Full matrix (all reproduced the same crash)

| Configuration | Result |
|---|---|
| Baseline | crash |
| 1280x720 output, 640x368 internal | crash |
| Volumetrics low | crash |
| RT shadows off (all three) | crash / passed once (intermittent) |
| `LARP_SHADER_REPLACE=0` (86 replacements off) | crash |
| `LARP_TITLE_WATCHDOG=0` | crash |
| Nine compute-heavy passes at low (GI, hair sim, particles, water sim/waves/tessellation, deepsurface, fur, tessellation) | crash |
| `bvh_quality=low` + geometry reduction (`object_detail_distance`, `small_cull_threshold`, `grass_lod`) | crash |
| `LARP_SKIP_BINK=1` + `LARP_SKIP_INTRO=1` | crash (the scene is in-engine; it has a HUD) |
| `stream_budget=2000`, RT pool 1024 MB | crash |

### Why it cannot be fixed from inside this pod

- The hang is inside a **translated shader**. The only way to change a shader is
  a translation switch, and the ones that would matter are compiled out.
- Naming the shader needs breadcrumbs, also compiled out. Building vkd3d-proton
  with them would name a vkd3d-side pipeline; but LarpCity does its own
  DXIL→SPIR-V translation, so the likely bug is in that translator, which we
  cannot recompile here.
- There is **no Linux TDR knob**: the driver's robust-channel recovery timeout
  is internal and cannot be changed from inside a container. If the pass were
  finite-but-long, raising it would help; it is not settable.
- Unprivileged user namespaces and `/dev/uinput` are unavailable, so a different
  runtime path and a virtual pad are both impossible.

### Remaining paths, in order

1. **Desktop test** with the v0.4.0 package. Same translation, different timing;
   may not reproduce.
2. **Upstream report** to the LarpCity project with this log and the dmon
   evidence. The evidence is strong and specific: 100% SM, 0% memory, 6-11 s,
   resolution- and settings-independent.
3. A LarpCity build compiled **with diagnostics**, which would allow
   `LARP_LOOP_REPORT` to name the program and `LARP_SHADER_LOOP_LIMIT` to bound
   the loop. That is the shortest route to an actual fix, and it is a build
   flag, not a code change.

## Building LarpCity with diagnostics (done, 2026-12-10)

The release build has the useful switches compiled out. A diagnostics build was
produced here from source, cross-compiled on Linux:

```
source:  github.com/larpcity/larp, branch release/v1.3.0, commit f2d29fea
command: cargo xwin build --target x86_64-pc-windows-msvc \
             --profile diag -p larp --features diagnostics
```

Host prerequisites that were needed (each was a separate failure on the way):

| Need | Why |
|---|---|
| `cargo-xwin` + `rustup target add x86_64-pc-windows-msvc` | MSVC cross toolchain |
| **`--target` passed explicitly** | without it, cargo compiled for the Linux host, and every Windows-only API "went missing" |
| `clang-cl` >= 19 | the MSVC STL headers reject anything older (`STL1000`) |
| `llvm-ar` 19 | `cc-rs` needs the archive tool for the target |
| `dxc` 1.10 | the build compiles the HLSL shader replacements to DXIL |
| `DXC=<path>/dxc` | how the build finds it |

Output: `target/x86_64-pc-windows-msvc/diag/larp.exe` (23 MB). It runs under the
existing Proton setup, reports `larp build dev`, keeps ray tracing on, and
**the loop report works**:

```
DEBUG loopreport: translated loops stopped by the iteration limit are named
                  (LARP_LOOP_REPORT)
```

Our plain `--release` build of the same commit also works (18 MB), but its hash
differs from the published one (`486050EC...`), as expected from a different
clang/VS/DXC.

## What the diagnostics build found

With the default limit (4096 iterations per lane per entry) **one** program hit
the cap, 13 s before the device was lost:

```
WARN loopreport: a translated loop was stopped by the iteration limit
     hash=1f1fbd86759b3da2  loop_at=0x1198
     loops=1 programs=1
```

- `1f1fbd86759b3da2` is a **replacement** compute shader (LarpCity ships a 12 KB
  hand-written DXIL for it), and it appears in the hung submissions (4 mentions).
- So the loop exists in both code paths: with replacements on and off, the same
  program runs and the same loop exceeds 4096 iterations.

## The cap is not a fix

Lowering `LARP_SHADER_LOOP_LIMIT` to 64 capped *many* programs at once
(`bba90b2f0ff2eada @0x9c8`, `ce30cb330ef34306 @0xac8`, `919bafe017d59512 @0xb08`,
and more). The picture became unusable and **the crash still happened**.

That means most of the title's loops legitimately exceed 64 iterations, and the
hang is not a loop that a global cap can absorb. The loop in `1f1fbd86...` is
real, data-driven and expensive; starving it destroys the effect without
preventing the device loss.

## Where this leaves the diagnosis

- A single program and loop are implicated with a concrete offset
  (`1f1fbd86759b3da2`, DXIL offset `0x1198`), but capping cannot fix it.
- The underlying cause is most likely the data driving that loop (bounds or
  termination values arriving wrong after translation), not the loop's shape.
- Fixing it needs a change to that replacement shader or to the translation,
  i.e. upstream work. Everything reachable from this pod has now been tried:
  settings, replacements, timing switches, other versions, and a full
  diagnostics build.

## Stub experiment: `1f1fbd86759b3da2` exonerated (2026-12-11)

A diagnostic stub was built for the strongest remaining suspect, the projected
decal classification pass:

- Source: `shaders/replace/1f1fbd86759b3da2.compute.hlsl` in the LarpCity tree
- Stub: after reading the tile word, it marks the tile empty and returns. The
  rest of `main` is left reachable through a condition that cannot hold for a
  real tile word (`word != 0x7fffffff`), so dxc cannot strip any view and the
  interface stays valid. Compiled with the build's own flags:

  ```
  dxc -nologo -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Qstrip_debug \
      -I shaders/replace  stub_1f1f.hlsl -Fo 1f1fbd86759b3da2.compute.dxil
  ```

  Result: 12,296 bytes vs the original 12,208 - interface intact.

- It was accepted and used:

  ```
  INFO shader_replace: shader replaced hash="1f1fbd86759b3da2" stage="compute"
       file=...\Larp-stub\bin\shader-replace\1f1fbd86759b3da2.compute.dxil
  ```

- **The title still crashed at the same cutscene**: peak SM 100 %, 10 samples at
  95 %+, `0x887A0005`.

So the decal classification pass is **not** the cause, despite appearing in the
hung submissions. Removing its work entirely changes nothing.

### What this means for the remaining hunt

- "Present in a hung frame" is not evidence: a frame contains thousands of
  programs and 30+ command lists.
- The loop guard does not cover replacement shaders, so a hang inside one of the
  86 replacements would leave no report. The stub technique above is the way to
  test any of them: build a no-op that keeps the interface, swap the `.dxil`,
  confirm the `shader replaced` line, and reproduce.
- That is a mechanical, repeatable procedure now, but it is one play-through per
  candidate, and 86 candidates remain.

## Upstream lead tested (2026-12-11)

A maintainer replied on the upstream issue and identified this as the "plane
shot" hang from their #1072: an early-story aerial shot over the city, right
before the boat scene. Two programs were named there from Nsight Aftermath:

| Program | Fault | Status upstream |
|---|---|---|
| `bad01f53f53248e5` | out-of-range LDS read by lanes outside EXEC | guard merged in #3531, landed **after** v1.3.0 |
| `e07a678d3f79d4cd` | misaligned `vec4` raw buffer load by such lanes | guard **never landed** |

Both programs are present in our hung frame. `bad01f53f53248e5` does not appear
anywhere in the v1.3.0 source tree, which is consistent with its guard landing
later.

### Tests and results

| Test | Result |
|---|---|
| Skip both programs at runtime (`LARP_SKIP_PROGRAMS=bad01f53...,e07a678...`, v1.3.0) | **crash** — both confirmed skipped, and neither appeared in the hung lists |
| Build `main` `d8d21dec` (contains #3531, "guard plane-shot idle LDS reads") | launches, RT on, **crash** at the shot |
| `main` + `VKD3D_DISABLE_EXTENSIONS=VK_NV_raw_access_chains` | **crash** |

So #3531 is necessary-looking but **not sufficient** here, and avoiding raw
access chains does not cover the remaining fault either. This matches the
maintainer's own note that in #1072 the LDS guard alone still hung and only the
(unmerged) raw-load guard got through.

### Tooling built along the way

- `LARP_SKIP_PROGRAMS=<hashes>` (branch `debug/skip-programs`, ~30 lines in
  `crates/larp-gpu/src/pipeline.rs`): drops named programs through the existing
  "does not translate, its pipelines' draws are dropped" path. Verified working.
- `LARP_SHADER_SAVE=<dir>`: dumps every translated shader by hash (used to find
  programs used at startup).
- Stub technique for replacements: compile a modified HLSL with the build's own
  dxc flags, keeping the rest of `main` reachable so the interface survives.

### Preserved artefacts

| Path | Contents |
|---|---|
| `/workspace/VI/BUILDS/` | `larp-diag.exe`, `larp-skip.exe`, `larp-main.exe`, stock v1.3.0, the stub replacement `.dxil`, SHA-256 sums |
| `/workspace/VI/SRC/larp-src-all.branches.bundle` | full git bundle: upstream `main`, `debug/skip-programs`, `build/main-plane` |
| `/workspace/VI/LOGS/` | compressed evidence logs (crash traces, dmon GPU traces, skip tests) |
| `/workspace/VI/SESSIONS/final-2026-12-11/` | settings, options, controls, launchers at the end of the session |

## Upstream follow-up: it is a census, not one program (2026-12-11)

The maintainer's second reply reframes the remaining work. Key facts from it:

- **No public raw-load guard exists.** `e07a678d3f79d4cd` appears on `main` only in
  `by_hash/stripped_gone.rs`. #3531 explicitly does not touch it, and #2410 left
  it out deliberately because there was no independently verified rule. The
  guard that worked in #1072 was a local patch by @Elinchi on v1.1.12.
- **Our skip result agrees with their reading.** We removed both named programs
  entirely and the shot still hung, so no guard on those two can achieve more.
  The rest of the hang on this build is in other programs.
- **#1072 Update 4 variants** (their A/B on a 3090):

  | Variant | Guards | Program set | Result |
  |---|---|---|---|
  | A | LDS **and** raw-load | census of **965** programs | passed |
  | B | LDS only | same 965 | hung |
  | C | LDS **and** raw-load | **125** programs | passed |

  `main` has **29** `IDLE_LDS_READS` entries today, so most of the census never
  landed.

- **Reproducing the census** needs translation on a 32-lane host:
  `set_host_max_wave(32)` plus the view-heap limits. Variants A and C showed
  artefacts on the water in the boat scene after the shot.
- @fragro's raw-load fault (#1365) came from **loaded data**, not idle lanes, so
  the idle-lane guard may not cover that case.

So the next experiment, when hardware is available, is **not** "obtain the guard
for `e07a678d3f79d4cd`" but "obtain or rebuild the census and apply both guards
across it". That is a translator-scale change, not a one-shader patch.

Their own `LARP_CARD_TIMES=1` test at a different hang (the opening credits) still
hung — one run, different scene and build — so it neither supports nor refutes a
timing mechanism for the plane shot. Our 3-of-3 pass should likewise be read as a
workaround for that shot on this hardware, not as evidence of the mechanism.

### Status

The GPU this was investigated on has been retired; no further runs are possible
here without new hardware. Everything needed to resume is preserved:

- This repository, branch `archive/session-2026-12-11`: the stock v1.3.0 binary,
  the `main` build, the diagnostics build, the skip-hook build, the decal stub
  `.dxil`, the LarpCity git bundle with `debug/skip-programs` and
  `build/main-plane`, and the crash/`dmon` logs.
- A mirror of the above plus the game saves on the server described in
  `archive/README.md`'s session notes.
