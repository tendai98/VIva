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
