# VIva v0.5.0 — GPU-hang diagnosis, and two tested launch profiles

This release is mostly knowledge: the title now runs on this hardware through a
**verified workaround**, and the GPU hang that stopped it has been characterised
precisely enough to be actionable.

## The hang, diagnosed

At one specific in-engine cutscene the GPU went to **100% SM with ~0% memory**
and stayed there for 6-11 seconds, then the driver reclaimed the stuck context
and the title died with `0x887A0005` (`VK_ERROR_DEVICE_LOST`).

Measured with `nvidia-smi dmon` sampling once per second:

```
normal play   sm 40-55 %
crash         sm 100 %, mem 0 %, held 6-11 s, then 0 % forever
```

Saturated compute with no memory traffic, and a duration that did not shorten
when the workload was reduced. That is a translated shader that does not
terminate — not a heavy pass, not a deadlock, not VRAM (9.8 GB of 23.6 GB).

Everything that could change or identify that shader was tested and failed:

| Lever | Result |
|---|---|
| 4K → 1080p → 720p (640x368 internal) | crash |
| Volumetrics low | crash |
| RT shadows off | crash |
| All 86 shader replacements off | crash |
| Nine compute-heavy passes at low | crash |
| `bvh_quality=low` + geometry reduction | crash |
| Bink/intro skip | crash (the scene is in-engine) |
| `LARP_WAIT_SPIN_US=200` | crash (peak SM 100%) |
| `LARP_OPT_LIST_REUSE=0` | crash (peak SM 100%) |
| `frame_rate=30` | crash (peak SM 100%) |
| `LARP_TITLE_WATCHDOG=0` | crash |
| v1.2.4 / v1.3.1-rc.3 LarpCity | fail to launch here |

Switches that turned out to be **compiled out** of the release build, producing
no effect at all: `LARP_SHADER_LOOP_LIMIT`, `LARP_LOOP_REPORT`,
`LARP_HOST_FLOAT`, `LARP_ONE_QUEUE`, and `VKD3D_CONFIG=breadcrumbs`.

## The workaround: two profiles

Only one change avoided the burst: `LARP_CARD_TIMES=1`, which adds per-frame
timing work to the layer's submission path.

| Profile | Launch | Behaviour |
|---|---|---|
| **HAVEN** | `scripts/harness-run-stable.sh` | passes the cutscene **3 of 3** runs, peak SM never above 94 %; costs layer CPU time in `preparing` (12-18.6 ms/frame) |
| **FAST** | `scripts/harness-run-fast.sh` | highest frame rate and draw counts; crashes at that cutscene (peak SM 100 %) |

`scripts/harness-restore-HAVEN.sh` restores HAVEN in one command from any state,
and `docs/profiles/` holds the exact `settings.ini`, `options.ini`,
`controls.ini` and notes for both.

It is a **timing workaround, not a cure**: the shader bug is still there. But it
is reproducible (3/3 versus ~10/10 failures), and the reason it works is itself
diagnostic — it perturbs the timing that decides whether the shader reaches its
bad state. Two other switches that add CPU work or extra submissions did *not*
reproduce it.

## Full offline package

Everything needed is bundled: GE-Proton 11-17 (571 MB, verified against the
official SHA-512) and LarpCity v1.3.0 (127 MB). No downloads on first run.

```sh
tar xzf VIva-v0.5.0-full-linux-x86_64.tar.gz
cd VIva-v0.5.0-full-linux-x86_64
./scripts/viva /path/to/game-folder
```

## Also in this release

- `docs/CRASHES.md` — full diagnosis, the dmon evidence, the complete matrix and
  why each remaining switch is inert.
- `docs/WORKAROUND.md` — the isolation experiment, the tally and the trade-off.
- `docs/REBOOT.md` — persistence and recovery, including HAVEN.
- `scripts/block-telemetry.sh` — stops the title's crash reporter uploading to
  the developer's Backtrace endpoint.

## Note on the native runtime

`vi-runtime` is unchanged: it reaches the GDK and DirectStorage boundary and does
not present a frame. The harness is what runs the title. Details in
`docs/PERF.md`.

No game files are included. GPL-3.0-or-later; see `CREDITS.md` and `LICENSE`.
