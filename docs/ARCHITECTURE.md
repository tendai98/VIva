# VI Linux — Architecture & Interfaces

Status: draft for M0/M1. Companion to `PROJECT-PLAN.md`.

This document fixes the **seams** between crates so work can proceed in parallel.
Names are provisional; behaviour is the contract.

---

## 1. Process model

```
vi-launcher (Tauri GUI, unprivileged)
   │  argv: --game <dir> --config <path> --log <fd>
   ▼
vi-runtime (native, same user)
   ├─ title threads      (created by the game, bridged into Linux)
   ├─ loader detours     (x86-64 patching inside the process)
   └─ gpu submit thread  (Vulkan queues, present)
```

- The launcher **never** maps game code; it only validates, configures, spawns.
- The runtime writes structured logs to stderr (JSON lines) and the launcher
  renders them.
- Exit codes are stable (see §9) so the GUI can give real advice.

---

## 2. Crate map

| Crate | Depends on | Owns |
|---|---|---|
| `vi-core` | — | config, paths, logging, policy guard |
| `vi-pe` | — | PE32+ parsing, import libraries |
| `vi-formats` | — | textures (BC/BCPack), XMA/Opus decode |
| `vi-game` | `vi-pe` | title-specific hooks, containers, settings |
| `vi-shader` | `vi-formats` | container parse, DXIL emit, SPIR-V |
| `vi-loader` | `vi-core`, `vi-pe` | mapping, relocation, imports, TLS, SEH |
| `vi-hle` | `vi-loader`, `vi-pe`, `vi-game` | Win32/GDK system surface |
| `vi-vk` | `vi-shader` | Vulkan device, resources, command translation |
| `vi-audio` | `vi-formats` | device output (PipeWire/ALSA) |
| `vi-input` | — | SDL3 pads + KBM |
| `vi-present` | `vi-vk` | swapchain, pacing, screenshots |
| `vi-runtime` (app) | all above | wiring, CLI, lifecycle |
| `vi-tools` (app) | `vi-pe`, `vi-shader`, `vi-game` | offline analysis (Linux-native) |
| `vi-launcher` (app) | — | Tauri GUI, spawns runtime |

Hard rule: **no `windows`/`windows-sys` outside `cfg(windows)` modules.** The
Linux build must not link Win32.

---

## 3. Loader interface (`vi-loader`)

```rust
/// A parsed, mapped image in this process.
pub struct Image {
    pub base: *mut u8,
    pub size: usize,
    pub entry: usize,
    pub build: BuildId,
}

pub struct BuildId { pub sha256: [u8; 32], pub version: Option<[u16; 4]> }

/// One import the title needs.
pub struct ImportSymbol { pub dll: String, pub name: String, pub ordinal: Option<u16> }

pub enum Resolution {
    Runtime(fn() -> usize),   // our HLE export
    Host(usize),              // resolved from a host shim (Linux: ours)
    Missing,                  // -> trap stub
}

pub trait ImportResolver {
    fn resolve(&self, sym: &ImportSymbol) -> Resolution;
}

pub trait Platform {
    fn map(&mut self, image: &PreparedImage) -> Result<Image>;
    fn protect(&mut self, addr: usize, len: usize, prot: Prot) -> Result<()>;
    fn current_thread_teb(&self) -> *mut u8;
}

pub fn prepare(path: &Path) -> Result<PreparedImage>; // pure, no OS calls
pub fn load(img: &PreparedImage, r: &dyn ImportResolver, p: &mut dyn Platform) -> Result<Image>;
```

**Threading contract:** every thread the title creates is registered with the
loader so TLS (`gs`-relative TEB) is installed before the first instruction and
torn down at exit. Detours must be re-entrant-safe and page-aligned.

**SEH contract:** `.pdata`/`.xdata` are parsed at load; the unwinder exposes
`RtlLookupFunctionEntry`, `RtlVirtualUnwind`, `RtlAddFunctionTable`. Any
unhandled exception aborts with a symbolised report (see §9).

---

## 4. HLE interface (`vi-hle`)

```rust
pub struct Module { pub name: &'static str, pub exports: &'static [Export] }
pub struct Export { pub name: &'static str, pub ordinal: Option<u16>, pub addr: usize }

pub fn modules() -> &'static [Module];          // GDK, XMem, d3d12_xs, audio, fs
pub fn platform() -> Box<dyn Platform>;         // the Linux implementation
```

Policy change from larp: there is **no host pass-through**. Anything the title
imports is now either implemented here, provided by `vi-loader` stubs (trap +
log), or explicitly `Missing`. `vi-tools census` produces the checklist.

Categories:
1. **Console-only** — `xgameruntime`, `xmem`, `d3d12_xs`, `dstorage`, `apu`.
2. **Win32 we must now own** — `kernel32`, `ntdll` subset, `ucrt`/`vcruntime`,
   `ole32`/COM, `bcrypt`, `dbghelp`, `xaudio2`, `mfplat`, `ws2_32` (stubs).
3. **Blocked** — anything requiring Windows kernel semantics; implement or trap.

---

## 5. GPU interface (`vi-vk`)

Backend-neutral trait so the HLE talks to one shape, and a future AMD backend
can slot in:

```rust
pub trait Gpu {
    fn create_device(&mut self, console: Console) -> Result<DeviceId>;
    fn create_resource(&mut self, d: ResourceDesc) -> Result<ResourceId>;
    fn create_heap(&mut self, d: HeapDesc) -> Result<HeapId>;
    fn create_pso(&mut self, d: PipeStateDesc) -> Result<PsoId>;
    fn create_queue(&mut self, kind: QueueKind) -> Result<QueueId>;
    fn submit(&mut self, q: QueueId, lists: &[ListId], fence: Option<FenceId>) -> Result<()>;
    fn present(&mut self, img: ResourceId) -> Result<PresentInfo>;
    // maps/copies/barriers/queries ...
}

pub trait CommandList {
    fn set_root(&mut self, index: u32, data: &[u32]);
    fn set_pso(&mut self, p: PsoId);
    fn draw(&mut self, args: DrawArgs);
    fn dispatch(&mut self, g: (u32,u32,u32));
    fn barrier(&mut self, b: Barrier);
    fn copy(&mut self, c: CopyOp);
}
```

### Memory model (the NVIDIA risk)
- The title thinks console memory is **unified**; CPU addresses are GPU addresses.
- xmem gets this on AMD via RADV aliasing/GTT. **NVIDIA has no equivalent.**
- `vi-vk` therefore owns a `MemoryArena`:
  - title VA space reserved up front (`RESERVE` + `PROT_NONE`);
  - backing pages chosen per use: device-local, host-visible (BAR), or staged;
  - tile/sparse emulation for streamed resources (Series X 6236 MB / S 3977 MB);
  - explicit `copy` when a CPU write must reach a device-only resource.
- Every allocation goes through `MemoryArena`; nothing calls Vulkan directly.

---

## 6. Shader interface (`vi-shader`)

```rust
pub struct Container { /* DXBC / DXIL / GFX10 payload */ }
pub enum HostCode { Dxil(Vec<u8>), Spirv(Vec<u8>) }

pub fn parse(bytes: &[u8]) -> Result<Vec<Container>>;
pub fn translate(c: &Container) -> Result<HostCode>; // today: DXIL
pub fn to_spirv(dxil: &[u8]) -> Result<Vec<u8>>;     // NEW: dxil-spirv FFI
```

- Keep the existing DXIL emitter.
- `to_spirv` is a thin FFI over vendored `dxil-spirv` (MIT).
- Cache key = BLAKE3(container bytes + translator version); cache in `cache/shaders`.
- `spirv-val` runs in tests/CI over the full corpus, not at runtime.

---

## 7. Audio & input

```rust
pub trait AudioSink { fn open(&mut self, cfg: AudioCfg) -> Result<()>; fn submit(&mut self, buf: &[f32]); }
pub trait InputSource { fn poll(&mut self) -> InputState; } // SDL3-backed
```

- Audio: decode XMA2/Opus with `vi-formats`, mix to `f32`, write PipeWire;
  fall back to ALSA; buffer target 20 ms.
- Input: SDL3; `bindings.ini` semantics from larp; 1:1 mouse aim preserved.

---

## 8. Config

`~/.config/vi/vi.toml` (launcher writes, runtime reads):

```toml
[game]
dir = "/games/game"
build = "1.0.2.1"

[runtime]
console = "series-s"        # series-s | series-x
frame_rate = 60
stream_budget_mb = 3977     # default per console
backend = "vulkan"
gpu_index = 0

[graphics]
resolution = "1920x1080"
upscaler = "fsr"            # fsr | native
fsr_mode = "quality"
ray_tracing = false

[input]
bindings = "default"

[log]
level = "info"
```

Env overrides remain supported (`VI_*`), highest precedence.

---

## 9. Runtime ↔ launcher contract

Exit codes:
| Code | Meaning |
|---:|---|
| 0 | clean exit |
| 10 | game folder invalid / build mismatch |
| 11 | GPU / Vulkan init failed |
| 12 | unimplemented import trapped |
| 13 | loader/SEH fault |
| 14 | out of memory / arena exhausted |
| 20 | generic crash (see report) |

Logs: JSON lines `{"t":"info","msg":"...","k":"v"}` on stderr.
Crash bundle: `~/.local/share/vi/crashes/<ts>/` with log, stack, config, build id.

---

## 10. Milestone interface freeze points

- **M0:** `vi-tools` CLI + `vi.toml` schema frozen.
- **M1:** `Platform`/`ImportResolver` traits frozen (loader + HLE can split).
- **M2:** `Gpu`/`CommandList` traits frozen (`vi-vk` can be swapped).
- **M3:** shader cache format frozen.

Anything after these points is additive only.
