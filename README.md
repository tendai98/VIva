# VIva

**VIva** is a native Linux runtime for the Xbox Series build of a title we refer
to as **[Title]**. You point it at a game folder you own; it loads and runs the
title's original x86-64 image on Linux with no Wine at runtime.

**Status:** early bring-up (B1). The title maps, runs its CRT and C++
initialisers, initialises the GDK runtime, and reaches DirectStorage and
ordinary file I/O. **It does not yet present a frame natively.** See
`docs/B1-LOG.md` and `STATUS.md`.

A separate **test harness** runs the title on Linux today, so it can be played
and measured while the native runtime is built. See `docs/HARNESS.md`.

## Quick start (test harness)

One command. It provisions Proton, LarpCity, a Wine prefix and the pipeline
cache under `~/.local/share/viva` on first run, then launches the title.

```sh
./scripts/viva /path/to/game-folder
```

You need an NVIDIA GPU (DXR tier 1.1), a recent NVIDIA driver, Vulkan, and about
15 GB of free disk for the prefix and cache. The first start also verifies the
title's pipelines, which takes a while; later starts are faster.

Useful overrides:

| Variable | Meaning |
|---|---|
| `VIVA_HOME` | where Proton/LarpCity/prefix/cache live |
| `VIVA_PROTON` | use an existing Proton directory (skips the download) |
| `VIVA_LARP` | use an existing `Larp` directory (skips the download) |
| `LARP_FRAME_RATE` | fps cap the title aims for (30 by default) |
| `VIVA_NO_LAUNCH=1` | provision only, do not start the title |

The harness is a test vehicle, not the product. It uses Wine components at
runtime; the native runtime does not.

## Layout

| Path | What |
|---|---|
| `crates/larp-*` | the compatibility-layer core (loader/HLE/formats/shader/GPU) |
| `crates/vi-loader` | Linux PE mapper, TEB/TLS, Win32/CRT/GDK/DStorage HLE |
| `apps/vi-runtime` | Linux front end that maps and runs the title |
| `apps/larp-tools` | native analysis CLI (inspect, shader-info, config) |
| `apps/vi-launcher` | Tauri 2 launcher (GUI) |
| `scripts/` | `viva` launcher and harness helpers |
| `docs/` | architecture, boot plan, quality bar, NVIDIA/RT plan, harness, performance |
| `tasks/` | backlog and boot checklist |

## Build from source

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release -p vi-runtime
cargo build --release -p larp-tools
```

Requires x86-64 Linux with glibc >= 2.35 (Ubuntu 22.04+, Debian 12+, Fedora 35+).

## Run the native runtime

```sh
./target/release/vi-runtime /path/to/[Title]/[title].exe
VI_IGNORE_TRAPS=1 ./target/release/vi-runtime ...   # bypass the title's debug asserts
```

The game folder (executable and `.rpf` assets) is **not** part of this
repository. Supply your own lawful copy.

## Credits

Derived from **VIctory** (Marvisak) and **larp/LarpCity** (gamingwithhomie),
with references from XCL, Darner, Leonida, VIctory-xmem, WineGDK, ScarlettX and
vilauncher. Full attribution and third-party licences: **[CREDITS.md](CREDITS.md)**.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

This project contains no game files, code, assets or keys, and is not
affiliated with or endorsed by [Title]'s developer or publisher.
