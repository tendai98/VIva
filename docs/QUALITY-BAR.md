# VI Linux — Quality Bar & Product Milestones

Companion to `PROJECT-PLAN.md` and `ARCHITECTURE.md`.

**Principle:** every milestone is *product-shaped*. We never ship a throwaway
"it boots" build and rewrite later. Each gate is a slice through the real
architecture (loader, HLE, Vulkan, shaders) at production quality, just with
fewer features enabled.

**Reference standard:** parity with the Windows layer (`larp` / `VIctory-xmem`)
at equal settings — same image, same frame rate, same features — on the same
hardware class.

---

## 1. Non-negotiables (any gate fails if violated)

| # | Rule |
|---|---|
| N1 | **No missing geometry or black/missing textures** in a shipped path |
| N2 | **No silent unimplemented imports.** A trap is a crash + report, never a wrong frame |
| N3 | **No unthrottled hitching.** Shader/pipeline compilation is warmed or budgeted |
| N4 | **Frame pacing correct**: capped 30/40/60 holds; no beat patterns |
| N5 | **Pixel parity** with the oracle within tolerance on a fixed route |
| N6 | **Clean exit** and recoverable crash; no leaked GPU memory across restarts |
| N7 | **Launcher never lies**: if the build/hash is wrong, it refuses with a reason |

---

## 2. Acceptance criteria per gate

### Q1 — Loader complete
- Real `game_scarlett_master.exe` maps, relocates, binds, runs TLS callbacks.
- Threads created/destroyed correctly; TLS visible on every thread.
- A thrown C++ exception unwinds through title frames to a handler.
- **Gate:** exe reaches its own allocator + window-creation imports; 30-minute
  soak with no loader fault.

### Q2 — Vulkan core
- Device, queues, command lists, fences, descriptor heaps, root signatures,
  PSOs, draws, copies, barriers, queries.
- `MemoryArena` handles the console's unified-memory contract (see ARCHITECTURE §5).
- **Gate:** translated textured quad renders at **exact pixel parity** on the
  target GPU; validation layers clean; no Vulkan errors at 1,000 frames.

### Q3 — Shader parity
- Full corpus (26,503) translates; `spirv-val` clean in CI.
- Content-addressed cache; warm-up path; no runtime compilation on the hot path.
- **Gate:** first-run warm-up bounded and documented; 2nd run has **zero
  shader-compile stalls** on a 5-minute route.

### Q4 — Menu & in-world correctness
- Title reaches menu, then gameplay, with audio + input working.
- No missing geometry; materials correct; UI/HUD presents.
- **Gate:** 10-minute play session, pixel-diff vs oracle within tolerance on
  fixed camera points; zero N1/N2 violations.

### Q5 — Performance parity
- Avg FPS and **1% lows** within 10% of the oracle at equal settings.
- Memory within budget (no swapping); GPU utilisation sane.
- **Gate:** benchmark route (xmem's `downtown`) matches oracle numbers;
  frame-time histogram has no >2-frame spikes after warm-up.

### Q6 — Product
- Launcher install → configure → play; AppImage + deb; presets; logs; crash
  bundles; version/config migration.
- **Gate:** clean-machine install, 2-hour soak, two restarts, no leak; docs
  complete; GPL notices shipped.

---

## 3. Feature ladder (what "parity" means, in order)

| Tier | Features | Needed for |
|---|---|---|
| F0 | 1080p, Series S profile, no RT, no FG, FSR quality | Q4/Q5 baseline |
| F1 | 1440p/4K output, Series X profile, FSR 3.1 | Q5 |
| F2 | Ray tracing (XDXR → `VK_KHR_acceleration_structure`) | parity |
| F3 | Frame generation (FSR FG), Reflex-equivalent pacing | parity |
| F4 | HDR, DualSense, benchmark/reporting | polish |

DLSS/Streamline are **out** (Windows/NVIDIA driver only); FSR replaces them.

---

## 4. How we measure

- **Oracle harness:** same save + same fixed route under `VIctory-xmem` on AMD;
  capture draw counts, resource states, and frame times; compare to native.
- **Pixel diff:** fixed camera positions, tolerance + ignore-list for known
  non-determinism (weather, traffic). Fail the gate on structural differences.
- **Frame times:** avg, median, 1% low, slowest 5-second window, and a
  spike histogram. No "feels smooth" claims.
- **Stutter:** count of frames > 2× the target interval after warm-up.
- **Memory:** peak VRAM/RSS, leak check across restarts.

---

## 5. Schedule implication (honest)

| Gate | Serial (1 eng) | With 2 eng in parallel |
|---|---|---|
| Q0 workbench | 3–6 wk | 3–4 wk |
| Q1 loader | 6–10 wk | 6–8 wk |
| Q2 Vulkan core | 10–16 wk | 8–12 wk |
| Q3 shaders | 4–8 wk | 3–5 wk |
| Q4 correctness | 8–14 wk | 6–10 wk |
| Q5 perf parity | 6–10 wk | 4–7 wk |
| Q6 product | 4–6 wk | 3–4 wk |
| **Total** | **~41–70 wk** | **~33–50 wk elapsed** |

This is the real cost of "good". It is *not* reduced by lowering quality; only
by reducing volume (done) and by reusing Leonida/xmem/vkd3d knowledge (planned).

---

## 6. What would change the number

- **Vendor choice.** The only proven Linux memory model (unified memory) is
  AMD/RADV via `VIctory-xmem`. On NVIDIA we must build the arena from scratch
  and validate it. AMD-first likely removes 3–6 weeks of memory-model risk.
- **Ray tracing scope.** F2 is the largest single feature-risk item; deferring
  it moves Q4 up but breaks parity.
- **Team size.** The table assumes one strong systems/graphics engineer.
  Two competent engineers on loader/HLE and GPU concurrently is the fastest
  credible path; more than that hits coordination cost.
