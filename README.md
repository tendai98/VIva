# VIva

**VIva** is a native Linux compatibility runtime for the Xbox Series build of a
title we refer to as **[Title]**. You point it at a game folder you own; it
loads and runs the title's original x86-64 image on Linux with no Wine at
runtime.

**Status:** early bring-up (B1). The title maps, runs its CRT and C++
initialisers, initialises the GDK runtime, and reaches DirectStorage and
ordinary file I/O. It does not yet present a frame natively. See `STATUS.md`
and `docs/B1-LOG.md`.

A separate **test harness** (Wine components: Proton's Wine + vkd3d-proton +
DXVK) can run the title on the same machine for testing; see `docs/HARNESS.md`.

## Layout

| Path | What |
|---|---|
| `crates/larp-*` | the compatibility-layer core (loader/HLE/formats/shader/GPU) |
| `crates/vi-loader` | Linux PE mapper, TEB/TLS, Win32/CRT/GDK/DStorage HLE |
| `apps/vi-runtime` | Linux front end that maps and runs the title |
| `apps/larp-tools` | native analysis CLI (inspect, shader-info, config) |
| `apps/vi-launcher` | Tauri 2 launcher (GUI) |
| `docs/` | architecture, boot plan, quality bar, NVIDIA/RT plan, B1 log, harness |
| `tasks/` | backlog and boot checklist |

## Build

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release -p vi-runtime
cargo build --release -p larp-tools
```

## Run

```sh
./target/release/vi-runtime /path/to/[Title]/[title].exe
```

The game folder (with its executable and `.rpf` assets) is **not** part of this
repository. Supply your own lawful copy.

## Credits

Derived from **VIctory** (Marvisak) and **larp/LarpCity** (gamingwithhomie),
with references from XCL, Darner, Leonida, VIctory-xmem, WineGDK, ScarlettX and
vilauncher. Full attribution and third-party licences: **[CREDITS.md](CREDITS.md)**.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

This project contains no game files, code, assets or keys, and is not
affiliated with or endorsed by [Title]'s developer or publisher.
