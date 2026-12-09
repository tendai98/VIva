# Status

Updated: 2026-12-09 (GPU node, B1 bring-up)

## Done

- [x] Surveyed all 27 projects (`docs/BASELINE.md`)
- [x] Pruned `cnf` 224 MB → 104 MB; added native `larp-tools`
- [x] Wrote architecture / quality-bar / NVIDIA-RT / boot / port-vs-rewrite docs
- [x] Scaffolded the Tauri launcher
- [x] **GPU node**: RTX 3090, Vulkan, Rust, Tauri libs, TigerVNC + noVNC
      (see `docs/GPU-NODE.md`)
- [x] **Persistent workspace** `/workspace/VI` (`~/VI` symlink)
- [x] Game repack transferred + **MD5 ALL_OK**; installed via WineHQ 11
      → `/workspace/VI/game/game`, build **1.0.2.1**, 209 GB
- [x] Import census: **587 functions / 68 DLLs** (`docs/imports-1.0.2.1.txt`)
- [x] **B1 loader written and running** (`crates/vi-loader`, `apps/vi-runtime`):
      - maps exe + 7 shipped DLLs, relocates them
      - binds 1186 imports (title/HLE/stub)
      - TEB/PEB, per-module TLS, GS
      - DLL TLS callbacks + DllMains, exe entry
      - CRT startup through `_initterm`, into C++ static initialisers
      - reaches the Xbox surface (`D3D12ConfigureVirtualMemoryX`, `XMemAlloc`)
      - ~300 kernel/CRT functions implemented (see `docs/B1-LOG.md`)

## Current blocker

- [ ] **SIGTRAP inside C++ initialiser `0x145f3b7d0`** — virtual call on a
      corrupted object (`rax=0x89240101`). Most likely missing **SEH /
      C++ exception dispatch**, or a CRT/locale object we stub incorrectly.
      Details + hypotheses in `docs/B1-LOG.md`.

## Next

1. Implement SEH: `RaiseException`, `RtlLookupFunctionEntry`,
   `RtlVirtualUnwind`, `RtlAddFunctionTable`, `__C_specific_handler`.
2. Or instrument the failing initialiser (log HLE calls / inspect the object).
3. Once past init: reach `WinMain`, then the first GDK/D3D12 device call — the
   hand-off point to `vi-vk`.

## Commands

```sh
export PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable
cd /workspace/VI/cnf/src/v1
cargo build --release -p vi-runtime --target-dir /home/tendai/target-larp
/home/tendai/target-larp/release/vi-runtime \
  /workspace/VI/game/game/game_scarlett_master.exe
```

## Notes

- Build artifacts in `/home/tendai/target-larp` are **ephemeral**; source is in
  `/workspace` (persistent).
- Kill by PID, not `pkill -f` with the pattern in the command line.

## B1 result (later on 2026-12-09)

- [x] Fixed `LoadLibraryExW(xgameruntime.dll)` gate (GDK DLL names accepted).
- [x] Reached the GDK dependency check. Diagnostic: *"XGameRuntime is missing
      required dependencies…"* — the fake module is not enough.
- [ ] **Next: port the GDK HLE** (`larp-hle/modules/xgameruntime.rs` +
      `xg`, `xgame`, `xmem`, `d3d12x`, `gameinput`, `lifecycle`) and resolve it
      through `GetProcAddress`. Then re-run → `XGameRuntimeInitialize` →
      D3D12 device creation.

## GDK HLE (latest)

- [x] `gdk.rs` ported: `XGameRuntimeInitialize`, `InitializeApiImpl*`,
      `QueryApiImpl`, `XErrorReport`.
- [x] GDK init accepted; three areas queried (see `docs/B1-LOG.md`) and
      currently `NOT_SUPPORTED`.
- [x] Added PSM notifications, WSA, threads (TEB/TLS per thread), topology,
      geo/locale, GameInput COM stub, `strtok_s` etc.
- [ ] Next: variadic `__stdio_common_*` (C shim), fix worker-thread trap,
      then implement the three GDK areas.

- [x] Variadic CRT formatting via `ms_abi` C shim (`src/shim.c`), `_strnicmp`.
- [ ] **DirectStorage** (`XCRDAPI.dll!DStorageGetFactory`): required; E_FAIL
      aborts. Implement factory/file/queue over POSIX next.

- [x] DirectStorage factory/queue/status/file + POSIX reads + zlib.
- [x] Win32 file API layer (`files.rs`).
- [ ] Internal TLS-based init assert after DStorage setup (`0x140006170`);
      likely a GDK area or DStorage detail.
