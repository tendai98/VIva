# VI Linux — Project Plan

**Goal:** one native Linux system — a GUI plus a runtime — that the user points at
a game folder (`game_scarlett_master.exe`, Xbox Series 1.0.2.1) and runs. No Wine
at runtime. Wine/components may be used only as reference and as a test oracle.

**Locked decisions (2026-12-08):**
- Backbone: **`larp` (Rust)** — keep its loader, HLE, formats, CLI.
- GPU: **port `Leonida`'s Vulkan + RDNA2→SPIR-V work** behind a Rust seam.
- First GPU vendor: **NVIDIA** (Vulkan, proprietary driver).
- Front end: **Tauri 2** (Linux AppImage/.deb), modelled on `VILauncher`.
- Shipped path is native; `VIctory-xmem` runs on a separate machine as oracle.

---

## 0. Status snapshot

| Item | State |
|---|---|
| Landscape surveyed | 24 projects classified (`BASELINE.md`) |
| `cnf` pruned | 224M → 104M (`build/b1` + `src/v1`) |
| Portable core on Linux | **Confirmed compiles** (`larp-core/pe/game/shader/tools`) |
| `larp-tools` scaffold | Added (`apps/larp-tools`), inspect/shader-info/config |
| Native GPU backend | None yet (only Leonida, C++) |
| Game folder | Not installed (`G6` is a FitGirl/FreeArc repack) |
| Compute | **This server: no GPU, 32 GB free disk — cannot validate or build at scale** |

---

## 1. Scope

### In scope
- A native Linux **runtime** that loads and runs the Xbox Series PE.
- A native Linux **GUI/launcher** that finds the game, configures, and launches.
- Vulkan rendering on NVIDIA, shader translation, audio, input, present.
- Packaging (AppImage/deb), first-run flow, config/presets, logs.

### Out of scope (for v1)
- Windows build maintenance (we fork; upstream keeps Windows).
- DLSS / Streamline / NVIDIA NGX (Windows-driver only).
- AMD/Intel GPU optimisation (must not regress, but NVIDIA is the target).
- Repack distribution; DRM/decryption of any kind.
- macOS.

---

## 2. Target architecture

```
┌──────────────────────────────────────────────────────────┐
│ vi-launcher  (Tauri 2: Rust + TS)                         │
│  • game-folder picker, build/hash check 1.0.2.1           │
│  • install/verify guidance (FitGirl), presets, logs       │
│  • spawns runtime, speaks JSON over stdin/stdout          │
└───────────────────────┬──────────────────────────────────┘
                        │ process + config
┌───────────────────────▼──────────────────────────────────┐
│ vi-runtime  (Rust, from larp)                             │
│  ├ vi-loader   manual PE mapper (mmap/mprotect), TEB/GS,  │
│  │             TLS, SEH/.pdata unwind, thread bridging     │
│  ├ vi-hle      Xbox GDK/XMem/d3d12_xs/audio/file shims     │
│  ├ vi-vk       Xbox D3D12.X → Vulkan (ash)                 │
│  ├ vi-shader   RDNA2/DXBC/DXIL → SPIR-V (dxil-spirv FFI)   │
│  ├ vi-audio    XMA/Opus → PipeWire                         │
│  ├ vi-input    SDL3 (pad + KBM)                            │
│  └ vi-present  VK_KHR_swapchain (Wayland/X11), pacing      │
└──────────────────────────────────────────────────────────┘
```

**Language boundary:** runtime stays Rust. Vendored C++ only where unavoidable:
`dxil-spirv` (MIT) for DXIL→SPIR-V, and optionally Leonida's `rdna2spirv` logic
ported/generated. Vulkan access via the `ash` crate, not C++.

---

## 3. Work breakdown

Estimates are **person-weeks for one experienced systems/graphics engineer**,
and assume the game folder is available. Ranges reflect unknowns.

### E0 — Environment & compute (blocking)
- Provision a Linux workstation: NVIDIA RTX (Ampere+), 64 GB RAM, 2 TB NVMe.
- Self-hosted CI runner for release builds; cache cargo + vendored deps.
- Provision an oracle box (AMD + Mesa/RADV + Proton + `VIctory-xmem`) for
  frame/state comparison. Can be a second machine or cloud GPU.
- Game install: ~250-350 GB unpacked.
**Exit:** `cargo build -p vi-runtime` and a Vulkan triangle both run on target.
*Effort: 1-2 wk.*

### E1 — Game acquisition on Linux (blocking for everything)
- Install the FitGirl repack on Linux: evaluate `innoextract` + FreeArc
  (`arc`/`unar`), else a one-time Wine-based installer (not a runtime dep).
- Build a **verifier**: expected files, sizes, SHA-256, build id 1.0.2.1.
- Define the "game folder" contract the runtime and GUI share.
**Exit:** folder passes verification; `larp-tools inspect` reads the exe.
*Effort: 1-3 wk (FreeArc is the risk).*

### E2 — Portable core & tooling (mostly done)
- `larp-tools` native: `inspect`, `lib-exports`, `shader-info`, `config`.
- Add: `census` (import surface), asset/shader corpus sweep, `--json` output.
- CI: Linux + Windows build matrix; clippy/fmt/test.
**Exit:** workbench binaries shipped; import census of the real title produced.
*Effort: 1-2 wk.*

### E3 — PE loader → Linux (high risk, high value)
- Manual mapper: sections, relocations, imports, TLS directory, delay imports.
- TEB/PEB emulation; **GS base** set per thread (`wrgsbase`/`arch_prctl`).
- Thread creation/teardown hooks; Windows x64 calling convention is native.
- TLS callbacks and static TLS allocation.
- SEH: `.pdata`/`.xdata` parsing → own unwinder + exception dispatch
  (`RtlAddFunctionTable`, `RtlLookupFunctionEntry`, `__C_specific_handler`).
- Stack guards, `VirtualAlloc/VirtualProtect` → `mmap/mprotect`, `FlushInstructionCache`.
**Exit:** a stand-in PE runs CRT startup, statics, heap, files, threads.
*Effort: 6-10 wk.*

### E4 — HLE: Win32/GDK surface
- Drive scope from `larp-tools census --missing` (the real title's imports).
- Split: (a) console-only APIs (GDK, XMem, d3d12_xs) implemented by us;
  (b) Windows APIs the larp design passes to the host — now ours:
  `kernel32`, `ntdll` subset, `ucrt`/`vcruntime`, `ole32`/COM, `bcrypt`,
  `dbghelp`, `xaudio2`, `mfplat`, `ws2_32` stubs (net refused), `dstorage`.
- Synchronisation: `WaitForSingleObject`, events, semaphores, SRW/CS → futex.
- Files/NT paths → POSIX; registry → virtual ini store; time/locale.
**Exit:** title reaches its allocator + window creation with no unimplemented traps.
*Effort: 10-18 wk (largest single stream).*

### E5 — GPU: Xbox D3D12.X → Vulkan (`vi-vk`)
- Port Leonida's `d3d12_vulkan` design onto `ash`:
  device/queues, allocators, command lists, fences, descriptor heaps,
  root signatures (user-data dwords), PSOs, draws/dispatches/ExecuteIndirect,
  resource states/barriers, queries, clears/copies.
- **NVIDIA specifics:** descriptor indexing limits, `robustness2`,
  bindless caps, `VK_EXT_*` availability; no RADV memory aliasing.
- **Memory model risk:** xmem relies on RADV alias/GTT; NVIDIA has no
  equivalent. Plan: explicit staging + resizable-BAR host-visible heaps,
  tile/sparse emulation, measured against Series X 6236 MB / S 3977 MB.
- Ray tracing: XDXR BVH4 → `VK_KHR_acceleration_structure` (Leonida has BLAS/TLAS).
**Exit:** `d3d12_draw_test` / textured quad at 4,096 exact pixels on NVIDIA.
*Effort: 10-16 wk.*

### E6 — Shaders: RDNA2/DXBC/DXIL → SPIR-V
- Vendor `dxil-spirv` (MIT) behind FFI; keep larp's DXIL emitter.
- Integrate Leonida's RDNA2 (GFX10) → SPIR-V translator or regenerate its
  logic; validate with `spirv-val` over the full corpus (26,503 shaders).
- Pipeline cache (content-addressed), warm-up flow, `LARP_*` switches.
**Exit:** full shader corpus translates + validates; PSOs build on NVIDIA.
*Effort: 4-8 wk.*

### E7 — Presentation & pacing
- Swapchain on Wayland and X11, HDR-less first; borderless/windowed.
- Frame limiting (30/40/60), frame generation via FSR where applicable.
- SteamOS/gamescope notes (from xmem docs) for the GUI.
**Exit:** game image on screen under both compositors.
*Effort: 2-4 wk.*

### E8 — Audio
- XMA2 decode (larp already has) + Opus; mix to PipeWire (fallback ALSA).
- Device selection, latency, volume; controller haptics out of scope.
*Effort: 2-3 wk.*

### E9 — Input
- SDL3: Xbox/DS4/DualSense pads; larp's `bindings.ini` model.
- Mouse look 1:1, menu/map mouse, weapon wheel.
*Effort: 2-3 wk (port existing logic).*

### E10 — Launcher (Tauri)
- Fork `VILauncher` shell: project list, game detection, per-title config.
- Runtime bridge: spawn, stream logs, exit codes, crash report bundle.
- First-run wizard, FitGirl install guidance, presets (potato→ultra).
- Packaging: AppImage + deb; optional Flatpak later.
*Effort: 3-5 wk.*

### E11 — Validation & performance
- Oracle harness: same save/route under xmem (Proton) vs native; compare
  draw counts, state, frame times (xmem already has benchmark routes).
- Automated smoke: boot → menu → in-world; screenshot diff tolerance.
- Profiling: Tracy (larp already instruments), GPU timings.
*Effort: ongoing, 6+ wk.*

### E12 — Release engineering
- Versioning, changelogs, config migration, crash reporting (opt-in).
- Licensing compliance (GPL-3.0-or-later + third-party notices).
*Effort: 2-3 wk.*

---

## 4. Milestones & exit criteria

| Milestone | Contents | Exit criteria |
|---|---|---|
| **M0 — Workbench** | E0, E1, E2 | `larp-tools` runs on Linux; game folder verified; census produced |
| **M1 — Loader** | E3 | Stand-in PE runs; real exe reaches CRT/heap/threads |
| **M2 — Window** | E3+E5 partial, E7 | Real exe creates a Vulkan device and presents a cleared frame |
| **M3 — First draw** | E5, E6 | Textured quad through translated RDNA2 shader, exact pixels |
| **M4 — Menu** | E4, E5, E8, E9 | Title reaches main menu with audio + input |
| **M5 — In-world** | E4, E5, E7, E11 | Gameplay on NVIDIA; stable 30 fps baseline |
| **M6 — Product** | E10, E12 | GUI install→play flow; AppImage/deb; documented requirements |

Critical path: **E1 → E3 → E4 → E5 → M4 → M5**. E6/E7 can run parallel after M1.

---

## 5. Compute & environment plan

This server **cannot** host the project:
- No GPU → Vulkan cannot be built, run, or validated.
- 32 GB free disk → game (~300 GB unpacked) and build tree do not fit.
- Single shared box → CI and interactive work would collide.

Required:
1. **Dev workstation:** Linux, NVIDIA RTX (Ampere+), 64 GB RAM, 2 TB NVMe,
   recent proprietary driver + Vulkan SDK. (~1 machine)
2. **CI runner:** self-hosted, CPU-only builds + tests; cache cargo and
   vendored C++ (`dxil-spirv`). Can be a cheaper box.
3. **Oracle:** AMD GPU + Mesa/RADV + Proton + `VIctory-xmem`, or cloud GPU
   on demand, for correctness comparison.
4. **Storage:** 2 TB+ for game copies and perf captures.

Until then, work that *is* possible here: documentation, code reading/refactors,
`larp-tools` source work, CI config authoring, launcher UI (no GPU needed).

---

## 6. Effort summary (rough)

| Stream | Weeks |
|---|---|
| E0-E2 setup/workbench | 3-6 |
| E3 loader | 6-10 |
| E4 HLE | 10-18 |
| E5 Vulkan GPU | 10-16 |
| E6 shaders | 4-8 |
| E7-E9 present/audio/input | 6-10 |
| E10 launcher | 3-5 |
| E11-E12 validation/release | 8-11 |
| **Total (serial)** | **~50-84 person-weeks** |

With 2 engineers in parallel on independent streams, roughly **8-14 months** to
M5, assuming no fundamental blocker in E4/E5. These are estimates, not promises;
E4 and E5 carry the schedule risk.

---

## 7. Risk register

| # | Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|---|
| R1 | FreeArc install on Linux fails | Medium | Blocking | One-time Wine install; or FreeArc-capable extractor; test early |
| R2 | NVIDIA lacks RADV memory aliasing (xmem design) | High | High | Own memory manager: staging + BAR host-visible + sparse emulation |
| R3 | HLE surface larger than expected | High | High | Census-driven scope; refuse/zero unimplemented; prioritise boot path |
| R4 | SEH/TLS emulation incomplete | High | High | Start with `.pdata` unwinder; fail loudly; oracle diffs |
| R5 | D3D12.X feature gaps (mesh shaders, PSO streams, tessellation) | Medium | High | Match Leonida's known gaps; gate features; report, not crash |
| R6 | Shader corpus edge cases | Medium | Medium | `spirv-val` gate; per-shader fallback; cache |
| R7 | Performance below playable | Medium | Medium | Presets; FSR; frame cap; profile early |
| R8 | GPL/third-party compliance | Low | Medium | Keep notices; no proprietary blobs; FSR via SDK |
| R9 | Upstream drift (larp moves fast) | Medium | Medium | Fork with periodic merges; isolate Windows-only code |
| R10 | Single dev bus factor | High | High | Document as we go (this plan + BASELINE) |

---

## 8. Proposed repo layout

```
vi/                         (fork of larp; GPL-3.0-or-later)
├── crates/
│   ├── vi-core / vi-pe / vi-formats / vi-game     (portable, as today)
│   ├── vi-shader                                   (+ dxil-spirv FFI, spirv)
│   ├── vi-loader     (Linux PE mapper; cfg(windows) keeps old path)
│   ├── vi-hle        (Win32/GDK shims; host policy removed)
│   ├── vi-vk         (NEW: Vulkan backend, `ash`)
│   ├── vi-audio      (NEW: PipeWire)
│   └── vi-input      (SDL3)
├── apps/
│   ├── vi-runtime    (was apps/larp)
│   ├── vi-tools      (native CLI; exists as larp-tools)
│   └── vi-launcher   (Tauri: src-tauri + web UI)
├── vendor/dxil-spirv (MIT, submodule)
├── vendor/leonida-notes (reference docs only, no GPL mixing issues)
└── docs/ (BASELINE, PLAN, PORTING, ARCHITECTURE, TESTING)
```

Keep a `cfg(windows)` path so the fork can still build for Windows while the
Linux path matures; delete the Windows host code only once M5 is stable.

---

## 9. Licensing

- Runtime stack is **GPL-3.0-or-later**; combined work stays GPL-3.0.
- `dxil-spirv` **MIT**, `vkd3d-shader` **LGPL-2.1**, FidelityFX SDK **MIT**:
  all compatible; ship notices.
- No game files, keys, or DRM circumvention in the repo.
- Tauri app may be GPL-3.0 to match; keep `THIRD-PARTY-NOTICES`.

---

## 10. Next actions (when compute exists)

1. Fix and finish `larp-tools` build (path fixed; rerun `cargo build -p larp-tools`).
2. Confirm E1: install `G6` on Linux, verify folder, run `larp-tools inspect`.
3. Run `larp-tools census --missing` against the title → E4 scope document.
4. Bring up `vi-vk` skeleton with `ash`: device + swapchain + clear.
5. Port the first Leonida test (`d3d12_draw_test`) to the Rust seam.
6. Stand up the Tauri shell against a stub runtime (no GPU needed).
7. Write `docs/ARCHITECTURE.md` from the E3/E4/E5 interfaces.

## 11. Open decisions

- **Language seam:** `ash` (Rust) vs a C++ `vi-vk` static lib with C ABI.
  Recommendation: `ash`, Leonida as reference only.
- **Shader path:** translate via `dxil-spirv` only, or also port Leonida's
  direct RDNA2→SPIR-V generator? Recommendation: `dxil-spirv` first (less code).
- **Game install:** one-time Wine installer vs native FreeArc extractor.
- **Windows path:** keep dual-target or cut Windows at M3.
