# Decisions

| # | Date | Decision | Rationale |
|---|---|---|---|
| D1 | 2026-12-08 | Runtime backbone is **`larp` (Rust)** | Most mature loader/HLE/formats; GPL-3.0 source reusable |
| D2 | 2026-12-08 | GPU backend is **Vulkan**, implemented in Rust (`ash`) | Native Linux; NVIDIA target |
| D3 | 2026-12-08 | Port **`Leonida`'s** D3D12→Vulkan + RDNA2→SPIR-V design | Only proven Vulkan+RDNA2 work in the tree |
| D4 | 2026-12-08 | **NVIDIA first** | Product target; accept the harder memory model |
| D5 | 2026-12-08 | **Ray tracing required at launch** | Parity, not a post-launch feature |
| D6 | 2026-12-08 | **Re-platform, not remake**: port semantics, replace bindings | Remaking discards years of reverse-engineered behaviour |
| D7 | 2026-12-08 | **No Wine at runtime**; xmem is an oracle only | Requirement |
| D8 | 2026-12-08 | **Boot-first vertical slice**, then quality gates | Makes progress measurable without throwaway code |
| D9 | 2026-12-08 | GUI is **Tauri 2** | Already ships Linux AppImage/deb |
| D10 | 2026-12-08 | Shaders: keep the DXIL emitter, add **`dxil-spirv`** for SPIR-V | Smallest correct path; MIT-licensed |
| D11 | 2026-12-08 | One title, one OS, one vendor for v1 | Volume cut, not quality cut |

## How decisions change

- A decision is superseded by a new row, never edited in place.
- G-A/G-C failures (`docs/NVIDIA-RT.md` §5) reopen D4/D5.
