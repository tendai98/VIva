# Boot Plan — the first vertical slice

**Definition of "boot":** the title's own process runs under our loader on
Linux, reaches its main loop, creates a Vulkan device, and presents at least one
frame. Quality is *not* assessed at boot; that is the Q-gates later.

Why boot first: it proves the three hard seams (loader, HLE, Vulkan device) end
to end, and every later feature is measured against a running title. But we
build each seam to its real design — no throwaway "hack it to boot" code.

**Rule:** never bypass a seam to reach the next step. If a step needs data from
the next layer, stop and build that layer's contract (`ARCHITECTURE.md`).

---

## B0 — Inputs ready (blocked on install)

**Goal:** a verified game folder on Linux.

- Install `G6` (FitGirl: Inno Setup + FreeArc). Options, in order:
  1. `innoextract` + FreeArc extractor (best; no Wine),
  2. one-time `setup.exe` under Wine (install only, never a runtime dep).
- Verify: `game_scarlett_master.exe` present; build **1.0.2.1**; sizes match the
  repack manifest.
- Record: folder path, hash of the exe, disk used.

**Done when:** `larp-tools inspect <exe>` prints sections/imports.
**Log:** `docs/BOOT-B0.md` (create on first run).

---

## B1 — Map and bind (CPU-only, can start now)

**Goal:** the PE is mapped in our process and every import is classified.

1. `vi-loader`: manual mapper — headers, sections, relocations, import table,
   TLS directory, delay imports. No `LoadLibrary`.
2. `vi-hle`: register Xbox modules; every other import resolves to a **trap
   stub** that logs `dll!function` and exits with code 12.
3. Run: `vi-runtime run <exe> --unimplemented=trap --boot-trace`.
4. Iterate the **first-failure loop**: each run names the next missing import;
   implement it or mark it intentionally unimplemented.

**Done when:** the entry point executes and the first unimplemented call is
identified (not a loader fault).
**Artifacts:** `census` output, running import checklist.
**Needs GPU:** no. A stub device is sufficient.

---

## B2 — CRT and heap

**Goal:** the title's C runtime initialises and its allocator works.

- Static initialisers, `__security_init_cookie`, TLS callbacks.
- Heap: `VirtualAlloc`/`VirtualProtect` → `mmap`/`mprotect`; `HeapAlloc` family.
- Unimplemented-policy `zero` for benign queries; `trap` for anything that
  affects state.

**Done when:** all constructors return; the title allocates and frees without
hitting a stub.

---

## B3 — Threads and synchronisation

**Goal:** the title creates threads and waits on them correctly.

- Thread creation → `clone`; TEB/GS installed per thread (`ARCHITECTURE.md` §3).
- `WaitForSingleObject`, events, semaphores, critical sections/SRW → futex.
- TLS destructors on thread exit.

**Done when:** a 60-second run with the title's worker threads is stable and
exiting cleanly.

---

## B4 — GDK platform init

**Goal:** `xgameruntime`/`xmem` initialise and the title reaches graphics setup.

- Implement the init/query surface the title actually calls (census-driven).
- User/profile, storage mount, time/locale, licence queries.
- Memory budget: Series S 3977 MB default (`--console series-s`).

**Done when:** the title asks to create a D3D12.X device.
**Needs GPU:** no (device creation is the boundary).

---

## B5 — Device creation on Vulkan

**Goal:** `D3D12XboxCreateDevice` returns a working device backed by Vulkan.

- `vi-vk`: instance/device, one graphics queue, allocator, command list, fence.
- `MemoryArena`: L0 `external_memory_host` → L1 ReBAR → L2 staging
  (`NVIDIA-RT.md` §1).
- No draws required yet; creation and a clear are enough.

**Done when:** the title proceeds past device creation without error.
**Needs GPU:** yes — first step that does.

---

## B6 — First present

**Goal:** one frame on screen.

- Swapchain via `VK_KHR_swapchain` (Wayland first, then X11).
- Clear the back buffer to the title's clear colour and present in a loop.
- Frame pacing: fixed 30/60 for now.

**Done when:** a window shows a stable clear frame; no validation errors for
1,000 presents.
**Artifacts:** screenshot, `logs/boot.log`, present timing.

---

## B7 — Menu

**Goal:** the title's own first screen.

- Shader translation online (`dxil-spirv`), pipeline cache, warm-up.
- Input (SDL3) and audio (PipeWire) enough for the menu.
- Fix the first material/HUD issues surfaced by pixel diff.

**Done when:** menu renders with HUD and responds to input.

---

## Working without a GPU

B1–B4 are CPU-only:
- `vi-runtime` runs headless; a `StubGpu` satisfies device imports and records
  calls.
- The boot trace is the product here: every run must end with a precise
  next-missing-symbol, exit code 12.
- This is how the project progresses on an ordinary Linux box.

## Exit codes (boot-relevant)

| Code | Meaning | Action |
|---:|---|---|
| 10 | invalid folder / build | fix input |
| 11 | GPU/Vulkan init failed | B5 |
| 12 | unimplemented import trapped | implement or mark |
| 13 | loader/SEH fault | loader bug |
| 14 | memory arena exhausted | B5 |
| 20 | crash | see report |

## Anti-goals

- Do **not** special-case the executable's build id with hacks; support
  **1.0.2.1** honestly and refuse others.
- Do **not** skip SEH/TLS to get further; they will crash later and be far
  harder to find.
- Do **not** tune performance before B7; correctness first, then `QUALITY-BAR`.
