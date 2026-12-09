# VI Linux — NVIDIA-first + Ray Tracing plan

Records the 2026-12-08 decisions and turns them into engineering constraints.

**Decisions:**
1. **NVIDIA is the first validated GPU** (Vulkan, proprietary driver).
2. **Ray tracing is required at launch** (parity, not a post-launch feature).

Consequence: the two hardest streams — the unified-memory arena and XDXR→Vulkan
RT — are both on the critical path. This document is how we de-risk them.

---

## 1. NVIDIA unified memory (the make-or-break)

The console's memory is unified: the title's CPU pointers are its GPU addresses,
and RADV can alias them (that is what `VIctory-xmem` relies on). **NVIDIA has no
aliasing and no GTT**, so we emulate the contract.

### Layered strategy (best → fallback)

| Tier | Mechanism | Use |
|---|---|---|
| L0 | `VK_EXT_external_memory_host` — import title pages as host-visible `VkDeviceMemory` | closest to unified; direct CPU writes the GPU reads |
| L1 | Resizable BAR present → device-local + host-visible heaps, one allocation | fast path when BAR covers VRAM |
| L2 | Staging: device-local resource + `vkCmdCopyBuffer` from a host buffer | default correctness path |
| L3 | Sparse residency (`VK_KHR` sparse + `VK_EXT_sparse_residency` where available) for streamed tiles | streamed world data |

### `MemoryArena` responsibilities
- Reserve the title's VA span up front (`mmap` `PROT_NONE`), hand out addresses.
- Classify every allocation: CPU-written, GPU-only, streamed, readback.
- Track page residency; copy on first GPU use when on L2; evict under pressure.
- Honour the console budgets: Series X **6236 MB**, Series S **3977 MB**
  (tile/streaming heaps), from `VICTORY_TILE_HEAP_MB` semantics.
- Bindless via `VK_EXT_descriptor_indexing`; addresses via
  `VK_KHR_buffer_device_address`.
- One module owns Vulkan memory; nothing else calls `vkAllocateMemory`.

### Hard requirements
- Query `minImportedHostPointerAlignment`; refuse L0 if the title's pages do not
  align.
- A **page-fault-free** hot path: no per-frame `vkQueueWaitIdle`.
- Budget ledger exposed to the diagnostics panel (the game's own F9/F10 UX).
- Soak test: 2 hours, no growth in VRAM/RSS, no `VK_ERROR_OUT_OF_DEVICE_MEMORY`.

**Risk owner:** single crate `vi-vk::arena`. Gate Q2 fails if L0/L1/L2 parity
is not proven on a fixed route.

---

## 2. Ray tracing: XDXR/BVH4 → Vulkan on NVIDIA

### What the title does
- Ships prebuilt **BVH4** packs (`*_bvh4.rpf`), and calls
  `BuildRaytracingAccelerationStructure` at runtime.
- Shaders issue **ray queries** (RDNA2 `image_bvh_intersect_ray` family) and
  read hit attributes.
- Console layout: 64-byte nodes, logical instance/geometry/primitive IDs.

### Translation approach
1. **Intercept builds, rebuild natively.** Do *not* translate BVH4 bytes into a
   Vulkan AS (the AS is opaque). Capture the geometry inputs at
   `BuildRaytracingAccelerationStructure` and submit them to
   `vkCmdBuildAccelerationStructuresKHR`. Keep a stable map
   `console(instance, geometry, primitive) → Vulkan IDs`.
2. **Refit vs rebuild.** Map the title's update/refit calls onto
   `VK_BUILD_ACCELERATION_STRUCTURE_MODE_UPDATE_KHR`.
3. **Ray queries in shaders.** RDNA2 RT ops → SPIR-V `OpRayQuery*`
   (`VK_KHR_ray_query`). If the title uses RT pipelines, map to
   `VK_KHR_ray_tracing_pipeline` + shader binding table.
4. **IDs must stay exact.** The parity tool requires identical hit IDs and
   distances; do not let Vulkan renumber.

### Correctness gate (already exists)
`VIctory-xmem/tools/rt-hit-parity.py` compares guest rays vs translated rays:
exact distances by default, exact candidate order/acceptance, masks and IDs.
- Export per-dispatch ray traces from the oracle and from `vi-vk`.
- Require **exit code 0** on the fixed scenes before Q4.
- Keep hardware loss counters and screenshots with the traces.

### Performance
- Rebuild cost: prefer refit; never full-rebuild a TLAS per frame.
- BVH input conversion must be staged once per build, not per dispatch.
- Denoise/AO passes are ordinary compute shaders → normal translation.

---

## 3. Schedule delta (vs QUALITY-BAR §5)

| Stream | Base | Added by these decisions |
|---|---|---|
| Q2 Vulkan core | 10–16 wk | +2–4 wk (NVIDIA arena from scratch) |
| Q4 correctness | 8–14 wk | +6–10 wk (RT: builds, ray queries, SBT, parity) |
| Q5 perf parity | 6–10 wk | +2–3 wk (RT perf, refit tuning) |
| **Totals** | 41–70 wk | **~51–87 wk serial · ~40–60 wk with 2 eng** |

RT is now inside the launch gate; there is no "ship raster, add RT later"
fallback. The parity tool is what keeps this tractable.

---

## 4. Risks introduced by these decisions

| # | Risk | Mitigation |
|---|---|---|
| N1 | `VK_EXT_external_memory_host` unavailable/restricted on target driver | L1/L2 fallbacks; detect at startup; report in config |
| N2 | Sparse residency not exposed on consumer NVIDIA | emulate tiles with copy-on-use; accept some stutter, budget it |
| N3 | AS build inputs not fully recoverable from the console call | validate against BVH4 packs + parity tool early (Q2) |
| N4 | Ray-query instruction coverage in translator | corpus sweep + per-shader fallback; fail loudly |
| N5 | RT perf on NVIDIA below console parity | presets, FSR at lower internal res, refit tuning |
| N6 | Debugging RT is slow | trace export + parity harness from day one |
| N7 | Driver bugs on proprietary NVIDIA | pin a tested driver; keep a matrix |

---

## 5. Decision gates (stop-the-line)

- **G-A (end Q2):** L0/L1/L2 arena parity on a fixed route; no OOM in 2 h soak.
- **G-B (mid Q4):** BLAS/TLAS built from intercepted inputs; a synthetic ray
  query matches the oracle exactly.
- **G-C (end Q4):** full RT scene parity on the fixed route, `rt-hit-parity`
  exit 0, 10-minute session.
- **G-D (end Q5):** RT frame time within 10% of oracle at equal settings.

If G-A or G-C fails, the honest response is to revisit the vendor decision —
not to ship a lower-quality result.
