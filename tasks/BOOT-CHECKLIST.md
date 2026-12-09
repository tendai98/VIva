# Boot checklist

Tick only when the "done when" in `docs/BOOT-PLAN.md` is met. Record evidence
(log, screenshot, census) next to each.

## B0 — Inputs
- [ ] Game installed on Linux
- [ ] `game_scarlett_master.exe` present
- [ ] Build = 1.0.2.1
- [ ] `larp-tools inspect` succeeds
- [ ] Census produced

## B1 — Map & bind
- [ ] PE mapped without `LoadLibrary`
- [ ] Relocations applied
- [ ] Imports classified (resolved / trap)
- [ ] TLS directory handled
- [ ] Entry point executes
- [ ] First missing symbol identified (exit 12)

## B2 — CRT & heap
- [ ] All static initialisers return
- [ ] TLS callbacks run
- [ ] Heap alloc/free works
- [ ] No state-affecting stub hit

## B3 — Threads & sync
- [ ] Threads created with TEB/GS
- [ ] `WaitForSingleObject` works
- [ ] Critical sections / SRW work
- [ ] 60 s run stable

## B4 — GDK init
- [ ] `xgameruntime` init
- [ ] `xmem` init
- [ ] Storage/user/profile queries
- [ ] Reaches device creation

## B5 — Device (GPU)
- [ ] Vulkan instance/device
- [ ] `MemoryArena` L0/L1/L2
- [ ] Allocator + command list + fence
- [ ] `D3D12XboxCreateDevice` returns

## B6 — First frame (GPU)
- [ ] Swapchain created
- [ ] Clear + present loop
- [ ] 1,000 presents, no validation errors
- [ ] Screenshot captured

## B7 — Menu (GPU)
- [ ] Shaders translate + cache
- [ ] Menu renders
- [ ] Input responds
- [ ] Audio opens
