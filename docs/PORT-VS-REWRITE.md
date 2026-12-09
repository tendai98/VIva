# Port vs rewrite

**Answer: port — with two subsystems replaced.** The accurate label is
**re-platforming**. We keep the layer's semantics and replace the two bindings
welded to Windows.

## Ported (design + most code)

| Subsystem | Why |
|---|---|
| `larp-core`, `larp-pe`, `larp-formats`, `larp-game`, `larp-pipeline` | Pure logic |
| `larp-shader` (most) | DXIL emitter and parsing are platform-neutral |
| `larp-hle` Xbox modules (GDK, XMem, d3d12_xs, audio, fs) | The compatibility knowledge |
| `larp-loader` logic | `prepare()`, binding model, detours, TLS ordering |
| `vi-tools` | Already runs on Linux |
| Leonida's design | D3D12→Vulkan mapping, RDNA2→SPIR-V |

## Replaced (cannot be ported)

| Subsystem | Why |
|---|---|
| Win32 host layer (~30 DLL groups) | Linux has no Windows to pass through to |
| GPU host (`larp-gpu`, ~106k LOC) | `ID3D12*` COM → Vulkan; backend is new, rules port |
| Loader OS calls | `LoadLibraryW`/`VirtualAlloc`/`RtlAdd*` → `mmap`/`mprotect`/own unwinder |
| Present / audio / input | DXGI → Vulkan; XAudio2 → PipeWire; Win32 → SDL3 |

## Why not remake

A remake throws away two years of reverse-engineered Xbox behaviour: D3D12.X
packet semantics, shader quirks, HLE edge cases, memory budgets. All of it is
GPL-3.0 source we may reuse, so a clean-room rewrite buys nothing.

## Why not a literal port

There is no Linux D3D12 and no Linux Win32. Those bindings are ~60% of the code
and can only be reimplemented against Vulkan and POSIX.

## Practical ratio

- ~20% reused as-is,
- ~25% adapted,
- ~55% new or rewritten (Vulkan backend, Win32 surface, PE mapping/SEH/TLS,
  present/audio/input).

**One-line rule:** *Port the behaviour, replace the bindings.*
