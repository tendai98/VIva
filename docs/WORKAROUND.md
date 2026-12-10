# Known-good configuration (2026-12-10)

The title got **past the cutscene that had crashed ~10 times in a row** with this
configuration. It is recorded here because it is the first reproducible
configuration that runs the game, and because the reason it works is itself
diagnostic.

## The configuration

| | |
|---|---|
| LarpCity | **v1.3.0** (the Windows FULL build) |
| Proton | **GE-Proton11-17-x86_64** |
| vkd3d-proton | 3.2 |
| NVIDIA driver | 595.112.7 |
| Display | 1920x1080 (Xtigervnc `:1`) |
| Ray tracing | on, tier 1.1, positions pool 512 MB |

Environment:

```sh
LARP_CARD_TIMES=1       # per-frame GPU timing - the functional change
LARP_SHADER_NAMES=1     # inert in this build (produced no output)
WINEPREFIX=/home/tendai/run/pfx
LARP_PIPELINE_CACHE_DIR=/dev/shm/larp-pipelines
VKD3D_CONFIG=dxr
```

Title settings in force: `resolution = 1920x1080`, `first_person = off`;
everything else at the title's own defaults. `frame_rate = 60`,
`stream_budget = default`.

Launch it with:

```sh
/home/tendai/run/run-stable.sh
```

## Why this is interesting

`LARP_SHADER_NAMES` did nothing (0 lines in the log). So the only functional
difference from the crashing runs is **`LARP_CARD_TIMES=1`**, which makes the
layer take per-frame GPU timing measurements. That adds work to the submission
path, which changes **timing**.

That matters because the crash is otherwise consistent with an infinite GPU
loop (100% SM, ~0% memory, until the driver reclaims the context). A change that
only perturbs timing should not defeat a genuine infinite loop. So this result
suggests the stall is a **race or timing-sensitive condition**, not a pure
runaway loop — or that the loop is entered from a timing-dependent state.

The earlier observation that the *same* configuration both passed and crashed
once supports that reading.

## Caveats — this is not yet proven

- It passed once. The identical configuration had also passed once before,
  without the flags. One pass is not proof.
- The instrumentation costs frame rate (measured ~12-22 fps in gameplay versus
  22-26 without).
- It has not been shown which part of `LARP_CARD_TIMES` matters, or whether a
  cheaper disturbance would do the same thing.

## Next steps

1. Run several sessions with this profile and count how often the cutscene
   passes, versus the unflagged profile. That turns an anecdote into a rate.
2. If it holds, find the cheapest disturbance that keeps it stable (for example
   a small deliberate delay in the submission path) so the frame rate does not
   pay for diagnostics.
3. Otherwise, the desktop test and the upstream report remain the fallbacks.

## Reproducing the files

`docs/profiles/known-good-2026-12-10/` holds the exact `settings.ini`,
`options.ini`, `controls.ini` and `PROFILE.txt` captured while the game was
running.

## Reproducibility check (2026-12-10, second run)

Attempt 2 with the same profile also passed the cutscene. The GPU log is the
interesting part:

| | Failing runs | Passing runs (with `LARP_CARD_TIMES=1`) |
|---|---|---|
| Peak SM | **100 %** held for 6-11 s | **89 %**, never reached 100 % |
| Samples at >= 90 % SM | many | **0** |
| Crash events | device lost | **0** |

Distribution over ~800 one-second samples: `90+: 0, 60-89: 68, 30-59: 112, <30: 619`.

So the runaway burst did not happen at all — the game did not merely survive the
loop, the loop never ran. Tally so far:

```
without LARP_CARD_TIMES:  ~10 runs, all crashed at the same cutscene
with    LARP_CARD_TIMES:    2 runs, both passed, peak SM 89 %
```

This is consistent with a **timing-dependent entry** into the bad state: the
instrumentation adds per-frame work to the submission path and perturbs the
timing that decides whether the shader reaches it.

`n = 2`. Suggestive, not proof. Next: confirm that `LARP_CARD_TIMES=1` alone
(without the inert `LARP_SHADER_NAMES`) reproduces the pass, and measure the
frame-rate cost of the instrumentation so we know whether this is shippable or
only a diagnostic.

## Run 3 (confirmation)

Third run with HAVEN also passed the cutscene. No crash events.

| | Failing runs | HAVEN (3 runs) |
|---|---|---|
| Peak SM | 100 % held 6-11 s | 89 %, 89 %, **94 %** |
| Samples at >= 95 % SM | many | **0, 0, 0** |
| Crashes | device lost | **0** |

```
without LARP_CARD_TIMES:  ~10 runs, all crashed at the same cutscene
with    LARP_CARD_TIMES:    3 runs, all passed, peak SM never above 94 %
```

## The cost of the workaround

The instrumentation inflates the layer's CPU submission path, which shows up as
`preparing` in the per-frame log:

| | preparing per frame | in-scene fps |
|---|---|---|
| Without `LARP_CARD_TIMES` | ~6-9 ms | 22-26 |
| HAVEN | **12-18.6 ms** | ~18-19 |

So the frame-rate dip is the diagnostic overhead on the CPU side, not extra GPU
work (GPU stays at 3-9 ms per frame).

## Next: a cheaper timing perturbation

The protection comes from changed submission timing, not from the measurements
themselves. `LARP_ONE_QUEUE=1` collapses the title's compute queues onto the
graphics queue, which is a real timing/topology change at essentially no cost.
If it reproduces the protection, the workaround becomes shippable; if not,
HAVEN stays as the fallback via `restore-HAVEN.sh`.

## Isolating the protective variable

Tally after testing every switch that actually engages (several others are
compiled out and do nothing):

| Configuration | Peak SM | Samples >= 95 % | Outcome |
|---|---|---|---|
| No flags | 100 % | many | crash (~10/10) |
| `LARP_WAIT_SPIN_US=200` (engaged) | **100 %** | 5 | **crash** |
| `LARP_OPT_LIST_REUSE=0` (engaged, `on=false`) | **100 %** | 11 | **crash** (fast: ~30 fps, good draw counts) |
| `LARP_ONE_QUEUE=1` | — | — | **inert** (no "host queues: one") |
| **HAVEN: `LARP_CARD_TIMES=1`** | 89 / 89 / 94 % | **0** | **pass (3/3)** |

So the protection is specific to what `LARP_CARD_TIMES` does: it adds per-frame
timing work to the submission path. Two switches that add analogous CPU work or
submissions (`LIST_REUSE=0`, `SKIP_UNTOUCHED_LISTS`) do **not** reproduce it, and
wait polling does not either.

### The trade-off, stated plainly

| | fps | stability at the cutscene |
|---|---|---|
| HAVEN (`CARD_TIMES=1`) | ~18-19 in scene | 3/3 passes, peak SM never above 94 % |
| No flags | ~22-26 in scene | crashes ~10/10 |

The cost is the instrumentation itself: `preparing` rises from ~6-9 ms to
12-18.6 ms per frame of layer CPU time. That is the price of the workaround.

### One idea left, if wanted

`frame_rate = 30` in `options.ini` changes the title frame cadence (33 ms
target instead of 60) and therefore the submission timing, at essentially no
cost. It has not been tested for stability. It is the last cheap candidate
before accepting HAVEN as the workaround.

### `frame_rate = 30` (final cheap candidate): negative

Applied and confirmed (`frame interval: asked by the title interval=33.333ms`),
`CARD_TIMES` off. Result:

```
peak SM 100%, 6 samples >= 95%, crash 0x887A0005 at the same cutscene
```

So frame pacing does not avoid the bad state either.

### Summary of the isolation

| Configuration | Peak SM | >=95% | Outcome |
|---|---|---|---|
| No flags | 100 % | many | crash (~10/10) |
| `LARP_WAIT_SPIN_US=200` | 100 % | 5 | crash |
| `LARP_OPT_LIST_REUSE=0` | 100 % | 11 | crash |
| `frame_rate=30` | 100 % | 6 | crash |
| `LARP_ONE_QUEUE=1` | - | - | inert |
| **HAVEN: `LARP_CARD_TIMES=1`** | 89/89/94 % | **0** | **pass 3/3** |

Only `LARP_CARD_TIMES` avoids the burst. It is not "more CPU work" or "more
submissions" in general - two switches that add those did not help.

## Two supported profiles

| Profile | Launch | Behaviour |
|---|---|---|
| **HAVEN** | `/home/tendai/run/run-stable.sh` | passes the cutscene 3/3; pays instrumentation cost in `preparing` (12-18.6 ms per frame) |
| **FAST** | `/home/tendai/run/run-fast.sh` | highest frame rate and draw counts; crashes at the cutscene (peak SM 100 %) |

Switching is one command, and `restore-HAVEN.sh` restores HAVEN from any state.

Note on frame-rate figures: medians taken across a whole session are dominated
by the menu, where the title sits at its 30 fps cap, so they do not compare
profiles well. The reliable difference measured between them is the layer CPU
time in `preparing`, not the headline fps.
