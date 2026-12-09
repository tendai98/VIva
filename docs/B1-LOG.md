# B1 log — native loader bring-up (2026-12-09)

Status: **the game's own code runs on Linux through CRT startup and into its
C++ static initialisers.** Currently stops on a `SIGTRAP` inside an initialiser.

## What runs today

`apps/vi-runtime` (new) + `crates/vi-loader` (new):

1. Maps `game_scarlett_master.exe` at its preferred base `0x140000000`.
2. Recursively maps the **7 shipped DLLs** it imports, relocating those whose
   preferred base `0x180000000` collides (msvcp140 keeps it; the rest move).
3. Binds **1186 imports**: title exports (315), kernel/CRT HLE (≈300+), stubs.
4. Builds TEB/PEB, installs per-module static TLS, sets `GS`.
5. Calls DLL TLS callbacks + DllMains, then the exe's TLS callbacks and entry.
6. Reaches `_initterm_e` (exe CRT), then `_initterm` (C++ initialisers).
7. Calls into the Xbox surface: `D3D12ConfigureVirtualMemoryX` and `XMemAlloc`.

Sample tail:

```
vi-loader: bound 1186 imports (title 315, hle ~300, stubs ~570)
vi-loader: TEB ..., PEB ..., GS installed, 3 TLS index(es)
initterm_e: call 0x1456a1c70
initterm_e: call 0x1456a1d28
initterm_e: call 0x1455dd354      (condition-variable init)
initterm: call 0x145c1b680        (registry + d3d12_xs + XMem)
... many C++ static initialisers ...
initterm: call 0x145f3b7d0        <-- stops here
```

## HLE implemented so far (crates/vi-loader/src/hle.rs)

- time/perf: GetSystemTimeAsFileTime, GetSystemTime/LocalTime, tick/query perf,
  `_time64`, gmtime/localtime, mktime, ftime, strftime
- identity: current process/thread ids, StartupInfo
- module/args: GetModuleHandleW/A (known system modules), GetModuleFileName,
  GetCommandLine, GetProcAddress (HLE lookup or generic-zero stub), LoadLibrary
- error/version: Get/SetLastError, version, processor features
- sync: SRW locks, critical sections, events, semaphores, mutexes,
  WaitForSingleObject(Ex), Set/ResetEvent, ReleaseSemaphore/Mutex
- heap/CRT: malloc/calloc/realloc/free, onexit tables, `_initterm(_e)`, errno,
  FLS, SLIST, locale locks/ctype, `_wcsdup`, string/memory, mb/wc conversion
- stdio: `__acrt_iob_func`, fwrite/fputs/fputc/fflush/fclose/fileno/setmode,
  stream-buffer pointers (variadic printf family returns 0, non-fatal)
- math: sin/cos/tan/sqrt/pow/exp/log/fabs/floor/ceil/round/trunc/fmod/hypot
  (+f32), exp2, log1p, copysign, ldexp, frexp, modf
- registry: virtual store — opens succeed, reads return ERROR_FILE_NOT_FOUND
- Xbox: `D3D12ConfigureVirtualMemoryX` (returns S_OK), XMemAlloc/Free/
  VirtualAlloc (host memory for now)

## Current failure

`initterm: call 0x145f3b7d0` → `SIGTRAP` at `0x145a91c22` (one byte past an
`int3` that follows a `ret`). At the trap `rax=0x89240101` (not a valid pointer).
The initialiser makes C++ **virtual calls** (`call [rax+0x50]`, `[rax+0x60]`),
so this looks like a corrupted vtable/object or an unwound exception.

Observed along the way (all fixed):
- relocations: PageRVA is image-relative (was adding `.reloc` RVA) → fixed.
- TLS: `TEB->ThreadLocalStoragePointer` must point at `Teb->TlsSlots` → fixed.
- locale: `___lc_locale_name_func` must return an array of `wchar_t*` → fixed.
- condition variables: `GetModuleHandleW("kernel32.dll")` must be non-null and
  `GetProcAddress` non-null → fake module handle + generic-zero stub.

## Hypotheses for the SIGTRAP (next session)

1. **C++ exceptions/SEH are not implemented.** A `throw` inside an initialiser
   would unwind through Windows SEH; with no dispatcher the process lands in
   padding. Needs `RaiseException`, `RtlLookupFunctionEntry`,
   `RtlVirtualUnwind`, `RtlAddFunctionTable`, `__C_specific_handler`.
2. **Object/vtable construction depends on a CRT detail we stub** (locale,
   `std::ios_base::Init`, `_get_stream_buffer_pointers`, `_create_locale`).
3. **`GetProcAddress` generic-zero** for a function that must return a real
   pointer or object.

## Repro / commands

```sh
export PATH="$HOME/.cargo/bin:$PATH" RUSTUP_TOOLCHAIN=stable
cd /workspace/VI/cnf/src/v1
cargo build --release -p vi-runtime --target-dir /home/tendai/target-larp
/home/tendai/target-larp/release/vi-runtime \
  /workspace/VI/game/game/game_scarlett_master.exe
```

Debug tooling available: `gdb`; Python IAT lookup (`scripts` on request),
`objdump` disassembly, `iat_lookup.py`/`pe_strings.py` used in-session.

Game: `/workspace/VI/game/game`, build **1.0.2.1**, 209 GB.

## Where B1 actually stopped (2026-12-09, later)

After all initialisers returned, the exe CRT called
`LoadLibraryExW(L"xgameruntime.dll")` (IAT `0x146793540`, name at
`0x14678e9a0`). It returned null, and the CRT's `__scrt_common_main` path
jumped to `int3` (`0x145a91c21`) — that was the SIGTRAP.

Fixes applied:
- `LoadLibraryExW`/`GetModuleHandleW` now accept the Xbox DLL names
  (`xgameruntime.dll`, `xmem.dll`, `d3d12_xs.dll`, `xg_xs.dll`, …) and return a
  fake non-null handle (`1`).
- Unknown `GetProcAddress` results return a generic-zero stub.

Next crash: null deref at `0x1455de020` in the UCRT/WinRT activation path. The
diagnostic string beside it is:

> **"XGameRuntime is missing required dependencies, run GamingRepair.exe to
> resolve."**

So the game loaded our fake `xgameruntime`, called a dynamically-resolved
function (which our generic stub answered with `S_OK`), and then dereferenced
the object it never filled.

### Conclusion and next step

B1 is complete to the boundary of the platform layer. The next work is the
**GDK HLE**:

1. Port `cnf/src/v1/crates/larp-hle/src/modules/xgameruntime.rs` (and the GDK
   modules it uses: `xg`, `xgame`, `xmem`, `d3d12x`, `gameinput`, `lifecycle`)
   into `vi-loader`/a new `vi-hle`.
2. Make `LoadLibraryExW("xgameruntime.dll")` return a handle whose
   `GetProcAddress` resolves those implementations (by name) instead of the
   generic stub.
3. Re-run: the dependency check should pass and the game should reach
   `XGameRuntimeInitialize` → D3D12 device creation (the `vi-vk` handoff).

`GetProcAddress` should probably return an `E_FAIL` stub, not `S_OK`, for
unknown functions until the HLE covers them.

## GDK HLE port (later)

`crates/vi-loader/src/gdk.rs` now provides the `xgameruntime` dispatcher,
resolved by name through `GetProcAddress`:

- `XGameRuntimeInitialize` / `Uninitialize`
- `InitializeApiImpl`, `InitializeApiImplEx`, `InitializeApiImplEx2`
- `UninitializeApiImpl`
- `QueryApiImpl` (logs each (provider, iid); returns `NOT_SUPPORTED`)
- `XErrorReport` (prints the title's error text)

The title's GDK stub now initialises successfully (the
"missing required dependencies" path is gone). Areas it queried:

| provider | interface |
|---|---|
| `073b7dcb-1fcf-4030-94be-e3c9eb623428` | same |
| `37e56907-2f10-41e8-b72f-36edb185331a` | `bf2346b2-39af-4658-b5ea-44713c7e83b3` |
| `01acd177-91f9-4763-a38e-ccbb55ce32e0` | same |

These are the GDK areas to implement next (not present in `larp-hle`'s
`xgameruntime` table — newer GDK version).

Also added for startup:
- PSM app-state/constrained notifications
- Winsock bootstrap (`WSAStartup` ordinal 115 etc.)
- `CreateThread` with per-thread TEB/TLS (`teb::new_thread_teb`)
- processor-group affinity/topology
- user geo/locale names
- GameInput: permissive COM stub (`GameInputCreate` returning `S_OK` with a
  32-slot vtable; methods log and return `S_OK`)
- `strtok_s`, `strnlen`, `strspn`, `strcspn`, `strpbrk`

## Current wall

After GDK init, the title calls `__stdio_common_vsprintf` and
`__stdio_common_vswprintf_s` (variadic formatting). They are currently
return-zero stubs; shortly after, a worker thread traps (unimplemented import)
or the process hits `SIGTRAP`.

Next work:
1. Implement the `__stdio_common_*` family. Rust cannot define C-variadic
   functions on stable, so add a tiny C shim (build.rs + `cc`) that receives
   the Windows `va_list` (a `char*` on x64) and formats into the title's buffer.
   Scope to the format specifiers the title actually uses (log formats).
2. Fix the worker-thread trap: run with `--unimplemented=trap` logging and
   capture which `dll!symbol` the worker hits (it races with SIGTRAP; gdb
   shows exit 12).
3. Then implement the three queried GDK areas (identify GUIDs against GDK
   headers) so `QueryApiImpl` returns objects instead of `NOT_SUPPORTED`.

## Beyond GDK init: DirectStorage (latest)

The variadic CRT formatters are now real (a `ms_abi` C shim, `src/shim.c`,
built with `cc`) and formatting works. Also added `_strnicmp`, `_wcsnicmp`.

The title now reaches **DirectStorage**:

```
XCRDAPI.dll!DStorageGetFactory
```

Returning `E_FAIL` makes the title abort (`SIGTRAP`), so a factory object is
required. Implementing DirectStorage is the next subsystem:

- `IDStorageFactory` (`OpenFile`, `CreateQueue`, …)
- `IDStorageFile` (`GetSize`, read requests)
- `IDStorageQueue` (`EnqueueRequest`, `Submit`, fences)
- backed by POSIX file I/O over the installed game directory.

This is the asset-streaming path (levels.rpf, audio.rpf, …), i.e. the bridge
from B1 into the runtime's file/GPU work.

### Current probe points

- `gdk:` lines show the three queried GDK areas (see the table above).
- `UNIMPLEMENTED dll!symbol` lines name the next missing API.
- `XErrorReport` prints the title's own error text.

## DirectStorage + file layer (latest)

Implemented in `vi-loader`:

- `dstorage.rs`: factory (IID `62959d11-…`), `OpenFile`, `CreateStatusArray`,
  `CreateQueue`, `SetStagingBufferSize`; queue `EnqueueRequest`,
  `EnqueueStatus`, `Submit`, `Close`; status array `IsComplete`/`GetResult`.
  Requests copy from file (`pread`) or memory; `ZLIB` inflates via a zlib C
  helper (`vi_inflate`); `BCPack` currently returns `E_NOTIMPL`.
- `files.rs`: POSIX-backed `CreateFileW/A`, `ReadFile`, `WriteFile`,
  `SetFilePointerEx`, `GetFileSizeEx`, `GetFileAttributesW/A/ExW`,
  `CreateDirectoryW`, `DeleteFileW`, `RemoveDirectoryW`, `MoveFileW`,
  `Get/SetCurrentDirectoryW`, `GetFullPathNameW`, `FindFirst/Next/Close`,
  `GetTempPathW`, `GetDiskFreeSpaceExW`, `CloseHandle` (file handles only).

Observed: factory created, staging buffer set (32 MiB), then the title hit an
internal assert:

```
call 0x140006170   ; returns false
test al,al
jne  ok
int3               ; SIGTRAP
```

`0x140006170` reads `gs:[...]` via the exe's `_tls_index` (`0x146e08b2c`) and
returns a per-thread boolean. This is a subsystem-initialisation check that
did not pass; likely one of the GDK areas we answered `NOT_SUPPORTED`
(`073b7dcb…`, `37e56907…`, `01acd177…`) or a DStorage detail.

Next: disassemble `0x140006170` to identify the flag it reads, then make that
initialisation succeed (possibly implement the first GDK area).

## GDK areas identified + TLS fix (latest)

Identified the queried interface GUIDs:

| GUID | area |
|---|---|
| `073b7dcb-1fcf-4030-94be-e3c9eb623428` | **XThreading** (`IXThreadingImpl`; slot 29 = `XThreadAssertNotTimeSensitive`) |
| `37e56907-2f10-41e8-b72f-36edb185331a` | **XNetworking** (`XNetworkingImpl`) |
| `01acd177-91f9-4763-a38e-ccbb55ce32e0` | **GameInput** area |

References found: **WineGDK** (`Weather-OS/WineGDK`, drops through
`dlls/xgameruntime`, LGPL), **ScarlettX** (`Freminet/ScarlettX`), and Leonida's
`tests/test_gdk_runtime_calls.py` (a generated slot table: e.g.
`XThreadingImpl/IXThreadingImpl` slot 29). `QueryApiImpl` ABI:
`RCX=class id, RDX=iid, R8=out`.

Implemented an XThreading stub object (32 slots, refs + void methods) and
return `NOT_SUPPORTED` for the other two. The worker-thread assert remains:
`[struct+0xc] == 0` after DStorage setup.

### Important fix made along the way

**TLS index order:** Windows assigns the **EXE** TLS index 0, then DLLs. We had
DLLs first, so the exe's `gs:[0x58][0]` pointed at an 8-byte DLL block and
crashed. Fixed (exe first). Also added `OpenThread` and per-thread
TLS-callback/`DllMain(DLL_THREAD_ATTACH)` notification for `CreateThread`.

### Next

- Port XThreading/XNetworking/GameInput method tables from WineGDK/Leonida's
  slot tables (LGPL-compatible).
- Re-run and identify which area the `[struct+0xc]` check needs.

## Assert follow-up

Returning stubs for XThreading (073b7dcb) and XNetworking (37e56907) does not
clear the worker-thread assert; the check at `0x142237178` still tests
`[struct+0xc] != 0` after DirectStorage setup.

The caller computes CPU/thread flags (`r14 & 0x20`, a switch over `r15-1`
selecting 1/2/4/8/16/32), calls `0x142213030` (writes a global flags word, then
builds a 16-byte block and calls a constructor), and then asserts a field of
its own struct. This looks like game-internal CPU-topology/thread setup, not a
GDK area — likely fed by `GetSystemInfo`/`GetLogicalProcessorInformation` or a
per-thread field.

Next: inspect the caller's struct origin and the CPU-info APIs it consumes;
consider richer `GetLogicalProcessorInformation` (cache/NUMA entries) and
`GetActiveProcessorGroupCount`.

## Assert: deeper trace

The asserting caller (around `0x142236f40`..`0x142237178`) parses a
feature table:

- `rsi` is a struct; `[rsi]` points at a sub-struct with:
  `+0x4c` count, `+0x50` array of `0x18`-byte entries, each with
  `+0x0` flags, `+0x4` fallback, `+0x8`/`+0xc` ids, `+0x10` a string.
- the string is `'|'`-separated feature names, `!name` negated
  (`0x21` check), parsed into a bitmask.
- `0x142213030` stores a global flags word and builds a 16-byte block.
- the check is `assert([rsi+0xc] != 0)`.

This is the renderer's **GPU/driver capability table** (vendor/device →
feature mask), not a GDK area. `[rsi+0xc]` is left zero, so the table/struct was
never populated — most likely the adapter/device identity step before it
failed or is stubbed (no DXGI/adapter query yet; `D3D12XboxCreateDevice` is
still an import stub).

Next:
1. Find the caller that builds `rsi` (who invokes `0x142236f40`) and what fills
   `+0x8/+0xc/+0x10/+0x4c/+0x50`.
2. Implement the adapter/device identity the table lookup needs, or seed the
   struct from the shipped driver/config data in the game folder.

## Harness attempts for a VNC-testable title (2026-12-09)

Three routes tried:

1. **Wine + packaged Windows build** (b1 and official LarpCity v1.3.0 NVIDIA):
   runs far (shaders, prompts, RT) then stops at
   `copies back: no readback buffer ... (WaterTarget) — stopping`.
   This is a Wine/D3D12 limitation, not the build.
2. **Proton (GE-Proton11-17) + Linux build**: blocked by the container:
   `bwrap: No permissions to create a new namespace` (unprivileged user
   namespaces are denied; `sysctl` is read-only).
3. **Wine + vkd3d-proton v3.2 DLLs**: `d3d12core.dll.D3D12GetInterface`
   unimplemented — the override does not take cleanly.

Conclusion: a VNC test of the title needs either (a) user namespaces enabled on
the pod (Proton), or (b) the native Vulkan backend. The native runtime is the
committed route.

Enable `VI_IGNORE_TRAPS=1` to pass the title's debug `int3` asserts during
bring-up.
