# Backlog

Ordered by the boot path (`docs/BOOT-PLAN.md`). `[B]` = CPU-only, `[G]` = needs GPU.

## Now (unblock boot)

| ID | Task | Gate | Who-blocked |
|---|---|---|---|
| T-001 | Install `G6` on Linux; verify build 1.0.2.1 | B0 | install method |
| T-002 | `larp-tools inspect` + `census` on the real exe | B0 | T-001 |
| T-003 | Manual PE mapper (`vi-loader::map`) [B] | B1 | — |
| T-004 | Trap stubs + boot trace (`--unimplemented=trap`) [B] | B1 | T-003 |
| T-005 | First-failure loop harness (script) [B] | B1 | T-004 |
| T-006 | `StubGpu` so device imports never block boot [B] | B1–B4 | — |

## Next

| ID | Task | Gate |
|---|---|---|
| T-010 | CRT init + heap (`VirtualAlloc` → `mmap`) [B] | B2 |
| T-011 | Threads + TEB/GS + TLS [B] | B3 |
| T-012 | Sync primitives → futex [B] | B3 |
| T-013 | GDK/XMem init surface (census-driven) [B] | B4 |
| T-020 | `vi-vk` device + queue + allocator [G] | B5 |
| T-021 | `MemoryArena` L0/L1/L2 [G] | B5 |
| T-022 | Swapchain (Wayland, then X11) + present [G] | B6 |
| T-030 | `dxil-spirv` FFI + shader cache [G] | B7 |
| T-031 | SDL3 input + PipeWire audio [B/G] | B7 |

## Later (quality gates)

`Q4` correctness, `Q5` performance parity, `Q6` product. See
`docs/QUALITY-BAR.md` and `docs/NVIDIA-RT.md`.

## Explicitly not now

- Windows build maintenance.
- macOS.
- AMD/Intel validation (oracle only).
- DLSS/Streamline.
