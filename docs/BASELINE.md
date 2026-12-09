# VI Baseline — a single GUI + native Linux runtime

Date: 2026-12-08 · Scope: `/home/tendai/VI` · Author: assessment pass

Goal: one system with a GUI that points at a game folder and runs the
Xbox Series build natively on Linux, without Wine. This document is the
baseline: what exists, what is reusable, what is missing.

---

## 1. Executive summary

- **24 projects.** 20 are Xbox-Series→PC compatibility layers (all forks of
  **VIctory**), 3 are launchers, 1 is a browser game, 1 is a game repack.
- **Only one project has a native Vulkan backend: `Leonida`** (C++). It also
  carries the only corpus-scale shader translator (RDNA2 → SPIR-V, 26,503
  shaders, `spirv-val` clean, validated on Linux).
- **The whole `larp`/VIctory family is Windows/D3D12-bound.** None has a Vulkan
  path. `cnf` (the pruned bundle) is `larp` — the most mature Rust runtime.
- **Only `VIctory-xmem` runs on Linux today — through Wine/Proton**, with
  patched RADV + vkd3d-proton. It is the proven *oracle*, not a native path.
- **The GUI already exists and is cross-platform: `VIlauncher` (Tauri 2)**,
  which ships a Linux AppImage and .deb.
- **Game delivery (`G6`) is a FitGirl repack** (Inno Setup + FreeArc, ~154 GB).
  It must be installed to a folder containing `game_scarlett_master.exe`
  before any runtime can use it.

Recommended baseline: **Tauri front-end + a Vulkan-backed runtime assembled
from Leonida's GPU/shader work over larp's mature HLE/loader/formats.**

---

## 2. Inventory

### Runtimes (Xbox Series → PC)

| Project | Size | Stack | Host GPU | State | Notes |
|---|---:|---|---|---|---|
| `larp` / `larpcity` | 103/87M | Rust | D3D12 | Most mature | Same commit `f9fca02` (2026-12-07). Source of `cnf`. LarpCity = current lineage |
| `larp-amd` | 64M | Rust | D3D12 | Active | Releases Windows-NVIDIA/AMD **and `linux-proton`** zips |
| `VIctory-xmem` | 29M | Rust | Vulkan via **Wine/Proton** | Maintained | **Linux + AMD only**, patched RADV maps console memory; rewrite planned privately |
| `MiniVI` (MiniXS) | 85M | Rust | D3D12 | Active | Low-memory focus; own GUI launcher (MiniXS-Launcher) |
| `ReVictory-RDNA3` | 173M | Rust | D3D12 | Active | Tuned for AMD RX 7000; based on larp v1.1.6 |
| `ReVIctory` | 352M | Rust | D3D12 | Active | Launcher v0.9.0, shader-pack updates, HWRT |
| `VIctory-MA` | 101M | Rust | D3D12 | Active | Performance + frame generation edition |
| `Darner` | 53M | Rust | D3D12 | Active | Source of mouse/keyboard support in larp |
| `Broadside-RT` | 29M | Rust | D3D12 | Active | Native ray tracing, hardware RT focus |
| `foxhound` | 60M | Rust | D3D12 | Active | Clean fork, documented loader/graphics split |
| `jaxe` | 19M | Rust | D3D12 | Active | NVIDIA build (+ `amd` branch) |
| `sixmoon` | 27M | Rust | D3D12 | Active | Own F1 menu, DLSS+FG |
| `longroad` | 17M | Rust | D3D12 | Active | RT + DLSS/FSR, NVIDIA/AMD/Intel |
| `victory` | 10M | Rust | D3D12 | Active | rorodev6 build, based on shadowdog00's |
| `victory-kryogenik` | 21M | Rust | D3D12 | Active | Build for 12 GB VRAM / 16 GB RAM |
| `Gimzy` | 687M | Rust | D3D12 | Fork builds | larp source v1/v2 + prebuilt V3/V4 zips |
| `TomBox` | 15M | Rust | D3D12 | Early | **Independent** runtime, not a VIctory fork |
| **`Leonida`** | 395M | **C++/CMake** | **Vulkan (native)** | Early | **Independent**; D3D12→Vulkan + RDNA2→SPIR-V; game does not boot yet |

### Launchers / front-ends

| Project | Size | Stack | Linux? | Notes |
|---|---:|---|---|---|
| `vilauncher` | 320M* | **Tauri 2** (Rust+TS) | **Yes — AppImage + .deb** | GPL-3.0. Install/update/play community projects. Best GUI base |
| `Leila` | 8.4M | **Tauri 2** | Buildable | "One click" launcher merging public ports |
| `AmericasLauncher` | 73M | **C#/WPF** (.NET) | No (separate repo) | GPL-3.0; Linux port is a separate project |
| `launchers/` | 320M | binaries | mixed | Prebuilt VILauncher AppImage/.deb/.exe + AmericasLauncher zip |
| `OceanDrive` | 126M | binaries | No | SpaYco Windows x64 distribution |

*includes shipped release binaries.

### Other

| Item | What |
|---|---|
| `cnf` | Pruned `larp` release (`build/b1`) + source (`src/v1`), 224M → **104M** |
| `leonida` (lowercase) | **Browser** [Title]-style game (Three.js + Rapier), MIT — not a runtime |
| `G6` | **FitGirl repack** of the game: Inno Setup 5.5.0 + FreeArc, 6 parts, ~154 GB |

---

## 3. Family tree

```
VIctory (Marvisak)  ── Windows, D3D12
   └─ larp / CNF-Larp (gamingwithhomie) = LarpCity
        ├─ larp-amd            (tendai98)      Windows + linux-proton
        ├─ MiniVI / MiniXS     (Androtim)
        ├─ ReVIctory           (ReTerryDavis)
        ├─ ReVictory-RDNA3     (VGLALALA)
        ├─ VIctory-MA          (MahanYTT)
        ├─ VIctory-xmem        (lobomfz)       Linux+AMD via Wine/Proton
        ├─ foxhound            (readmet3xt-lab)
        ├─ jaxe                (eikkapine)
        ├─ sixmoon             (srmoon)
        ├─ longroad            (Lesloo)
        ├─ Darner              (tyr0nsur)
        ├─ Broadside-RT        (Kemerd)
        ├─ victory             (rorodev6)
        ├─ victory-kryogenik   (Kryogenik)
        └─ Gimzy               (builds)
Independent architectures:  Leonida (C++/Vulkan),  TomBox (Rust)
```

All runtimes are **GPL-3.0-or-later**. Any combined system inherits that.

---

## 4. Game delivery: `G6` (do not unpack yet)

- `setup.exe` — **Inno Setup 5.5.0** (32-bit stub)
- `fg-01..06.bin` — **FreeArc** archives (magic `ArC`), 77.7 / 50.6 / 21.8 /
  7.7 GB / 432 MB / 2.3 MB → ~154 GB compressed
- `MD5/` + `QuickSFV.EXE` + `fitgirl-bins.md5` — integrity check

Implications:
- Output after install = folder with **`game_scarlett_master.exe`** (build
  **1.0.2.1** Xbox Series). That folder is the launcher's target.
- **Linux install is a problem:** `innoextract` handles Inno Setup but not
  FitGirl's FreeArc compression. Options: run `setup.exe` under Wine
  (install-time only, not a runtime), or add a FreeArc-capable extractor.
- Repacked/third-party builds are explicitly **unsupported** by the upstream
  projects; treat as user-supplied input only.

---

## 5. Key technical findings

1. **No native Vulkan anywhere in the larp family.** `larp-gpu` (~106k LOC) is
   hard-wired to `ID3D12*` COM + DXGI. Every fork inherits this.
2. **`Leonida` is the only Vulkan-native runtime**, and the only one whose
   shader translator is proven at scale:
   - RDNA2 (XBCH/FSSM) → **SPIR-V**: **26,503 / 26,503** translated,
     `spirv-val` clean (including a Linux rerun).
   - D3D12→Vulkan device behind the Xbox-ABI proxy: queues, lists, fences,
     descriptor heaps, committed/placed resources, clears, queries; root
     signatures, graphics/compute PSOs, draws, dispatches, `ExecuteIndirect`,
     present; XDXR BVH4 for ray tracing.
   - **Not** implemented: buffer SRVs, `CreatePipelineState` streams,
     tessellation/stream-out, mesh shaders reported unsupported.
   - **The game does not boot** — its executable was never available to them.
3. **`VIctory-xmem` is the only Linux *running* path**, and it is Wine/Proton:
   builds the Windows target, patches Mesa/RADV + vkd3d-proton + Wine, maps
   console memory (GTT) into the GPU. Documents the memory model (tile heap
   6236 MB Series X / 3977 MB Series S, `VICTORY_TILE_HEAP_MB`, 12 GB fixed
   allocation) — valuable regardless of backend.
4. **GUI is solved cross-platform** by Tauri: `VILauncher` ships AppImage/.deb;
   `Leila` is Tauri too. `AmericasLauncher` is WPF (Windows-only).
5. **`cnf` is `larp`**: the most mature Rust implementation of
   loader + HLE (Xbox API surface) + formats + shader containers. Its GPU host
   side is the D3D12 bottleneck.
6. **Two viable GPU strategies for native Linux:**
   - **A. Port Leonida's approach into larp** (Vulkan backend + its RDNA2→SPIR-V
     translator). Keeps larp's mature Rust HLE/loader; replaces ~106k LOC of
     D3D12 with Vulkan.
   - **B. Build on Leonida directly** (C++). Already Vulkan; richer shader
     pipeline; but smaller HLE and no boot.

---

## 6. Recommended baseline architecture

```
┌──────────────────────────────────────────────┐
│ GUI (Tauri 2, native Linux: AppImage/.deb)   │  VILauncher/Leila patterns
│  • game folder picker + build check (1.0.2.1)│
│  • FitGirl install guidance                   │
│  • runtime config (presets, console, output)  │
└───────────────────┬──────────────────────────┘
                    │ spawn + config
┌───────────────────▼──────────────────────────┐
│ Runtime (native Linux, no Wine)               │
│  loader   : manual PE mapper (mmap/mprotect)  │
│  HLE      : Xbox GDK/XMem/d3d12_xs shims      │
│  gpu      : Xbox D3D12.X → Vulkan             │
│  shaders  : RDNA2/DXBC → SPIR-V (dxil-spirv)  │
│  audio    : XMA/Opus → PipeWire               │
│  input    : SDL3 (cross-platform)             │
└──────────────────────────────────────────────┘
```

Concrete recommendation:
- **Front-end:** fork/adapt **VILauncher** (Tauri) — it already bundles Linux.
- **Runtime skeleton:** start from **larp (`cnf`/`src/v1`)** for loader, HLE,
  formats, and the CLI (`inspect`, `census`, `shader-info`) — these are mature
  and mostly portable.
- **GPU + shaders:** port **Leonida**'s `vulkan_*` and `rdna2spirv` work rather
  than starting cold; it is the only proven Vulkan/RDNA2 path in the tree.
- **Keep `VIctory-xmem` as the correctness oracle** (run under Proton to
  compare frames/state), never as the shipped path.
- **Do not** attempt a native Win32 reimplementation from zero: scope the host
  surface with `larp census --missing` against the installed game.

---

## 7. Risks and constraints

| Risk | Impact |
|---|---|
| FitGirl/FreeArc install on Linux | Blocks everything until the game folder exists |
| No game executable in Leonida dev package | Leonida's boot path is unproven end-to-end |
| DLSS is Windows/NVIDIA-only | Cannot be reproduced natively; drop it. FSR via FidelityFX Vulkan SDK |
| GPL-3.0 across the stack | Combined distribution must be GPL-3.0; fine, but plan it |
| Two architectures (Rust larp vs C++ Leonida) | Language split raises cost; choose one backbone |
| D3D12 feature coverage | Buffer SRVs, PSO streams, tessellation, stream-out, mesh shaders are known gaps in Leonida |
| Repack provenance | Upstream projects do not support FitGirl builds; treat as untrusted input |

---

## 8. Next steps (checklist)

1. [ ] Decide backbone: **Rust(larp)+port Leonida GPU** vs **C++(Leonida)**.
2. [ ] Install/obtain the game folder (resolve FreeArc on Linux).
3. [ ] Build larp's CLI natively on Linux (`inspect`, `census`, `shader-info`)
       with `larp-shader/host` gated off — the workbench.
4. [ ] Run `larp census --missing` on the installed game → Win32 surface list.
5. [ ] Stand up a Tauri shell that only: picks the folder, validates the build,
       writes config, spawns a stub runtime.
6. [ ] Prototype Vulkan present + one translated draw (Leonida tests as ref).
7. [ ] Wire end-to-end: Tauri → runtime → game → frame.
