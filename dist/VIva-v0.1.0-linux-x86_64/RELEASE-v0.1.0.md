# VIva v0.1.0 — first compiled release (bring-up)

This is the first compiled release of **VIva**, a native Linux compatibility
runtime for the Xbox Series build of **[Title]**. It is an early bring-up
build, not a playable runtime.

## What it does

- Maps the title's x86-64 PE and the DLLs it ships, relocating them.
- Binds imports to title exports, a kernel/CRT HLE, or reporting stubs.
- Builds a TEB/PEB, per-module static TLS and GS, runs TLS callbacks and
  `DllMain`s.
- Runs the CRT, C++ static initialisers and the GDK runtime handshake.
- Implements DirectStorage (factory/queue/status/file) over POSIX, plus a
  Win32 file layer.

## What it does not do yet

- No Vulkan backend, so it does not create a GPU device or present a frame.
- GDK storage/game-save areas are stubs.

## Binaries

| File | What |
|---|---|
| `vi-runtime` | maps and runs the title (bring-up) |
| `larp-tools` | native analysis CLI (`inspect`, `shader-info`, `config`) |

## Run

```sh
./vi-runtime /path/to/[Title]/[title].exe
VI_IGNORE_TRAPS=1 ./vi-runtime ...   # bypass the title's debug int3 asserts
```

The game files are **not** included. Supply your own lawful copy.

## Testing note

A separate test harness (Proton's Wine + vkd3d-proton + DXVK) can run the
title on Linux for testing; see `docs/HARNESS.md` in the repository.

## Credits / licence

Derived from VIctory and larp/LarpCity, with references from XCL, Darner,
Leonida, VIctory-xmem, WineGDK, ScarlettX and vilauncher. See `CREDITS.md`.
GPL-3.0-or-later; see `LICENSE`.
