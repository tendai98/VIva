# VIva v0.4.0 — full offline package

Everything needed to run the title is **in this archive**. No downloads, no
package manager, no system-wide install.

## This is a "full" bundle

| Bundled | Size |
|---|---|
| GE-Proton 11-17 (`vendor/GE-Proton11-17-x86_64.tar.gz`) | 571 MB, official SHA-512 |
| LarpCity v1.3.0 Windows FULL (`vendor/larp-v1.3.0-windows-FULL.zip`) | 127 MB |
| `vi-runtime`, `larp-tools` | 17 MB |
| scripts, docs | < 1 MB |

`scripts/viva` prefers the bundled files and only falls back to downloading if
they are missing.

```sh
tar xzf VIva-v0.4.0-full-linux-x86_64.tar.gz
cd VIva-v0.4.0-full-linux-x86_64
./scripts/viva /path/to/game-folder
```

First run creates a Wine prefix (~1 minute), then starts the title. It needs
~15 GB free for the prefix and cache, plus the game itself.

## Fixed in this release

**Do not install `nvapi64.dll`.** Installing Proton's NVAPI into the prefix
makes the layer report *host ray tracing off*, which removes the title's
ray-tracing structures, and the title then dies at launch:

```
copies back: no readback buffer for a texture the CPU reads by address (WaterTarget)
```

That is the same failure the plain-Wine attempts hit at the start of the
project. The launcher no longer installs it, and `docs/CRASHES.md` records the
regression. Removing the DLL restores `host ray tracing: on, tier=1.1` and the
title launches normally.

## Known issue (open)

A **GPU hang** can occur later in the game, in a room with strong light shafts:
pixel glitching, light brightening and dimming, frame rate decaying 30 -> 26 ->
15 fps, then `0x887A0005` (`DXGI_ERROR_DEVICE_REMOVED`) after an ~11 s stall.
VRAM was not exhausted (11 GB of 22.9 GB). Full analysis, evidence and the
method to capture the underlying Vulkan fault are in `docs/CRASHES.md`. It is
not fixed.

`nv-profile --mb 2048`, the upstream README's remedy for `0x887A0005`, cannot
be used here: the layer masks the GPU as Xbox hardware so NVAPI refuses, and
the setting configures the Windows D3D12 driver heap, which does not exist
under vkd3d-proton.

## Also in this release

- `docs/CRASHES.md` — the device-removal analysis and the NVAPI regression.
- `docs/REBOOT.md` — what is persistent vs ephemeral, and recovery steps.
- `docs/PERF.md` — matched-scene measurements: 22-26 fps on the reference node,
  frame-time split (~27-32 ms GPU, 8-11 ms layer, ~28 ms title CPU/sync), and
  every configuration lever tested with its verdict.
- `scripts/` — `viva` plus the harness, benchmark and restore helpers.
- Prompts default to keyboard, so the title shows `Z`/`X` instead of controller
  glyphs.

## Requirements

- x86-64 Linux with glibc >= 2.35 (Ubuntu 22.04+, Debian 12+, Fedora 35+)
- NVIDIA GPU with DXR tier 1.1 and a current driver
- Vulkan loader, `unzip`, `tar`
- `curl` or `wget` only if you delete the bundled files

## What this is not

The native runtime (`vi-runtime`) still does not present a frame; it reaches the
GDK and DirectStorage boundary. The harness runs the title using Wine
components and is a test vehicle, not the product. `docs/PERF.md` explains where
the frame time goes and why the harness is capped.

No game files are included. Supply your own lawful copy.
GPL-3.0-or-later. Derived from VIctory and larp/LarpCity; see `CREDITS.md`.
