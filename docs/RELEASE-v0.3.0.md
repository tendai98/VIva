# VIva v0.3.0 — one-command launch

Adds a self-provisioning launcher, so the title starts with one command on a
fresh NVIDIA Linux machine instead of a manual setup.

## Quick start

```sh
./scripts/viva /path/to/game-folder
```

On first run it provisions, under `~/.local/share/viva` (or `$VIVA_HOME`):

1. **GE-Proton 11-17**, downloaded from the official release and checked
   against its SHA-512.
2. **LarpCity v1.3.0** (Windows FULL), downloaded from its official release.
3. A **Wine prefix**, created with Proton's own `wine wineboot`.
4. The **host DLL substitutions**: DXVK's `dxgi`, vkd3d-proton's
   `d3d12`/`d3d12core`, plus `d3dcompiler_47` and `libvkd3d-*` from Proton's
   default prefix.
5. A **pipeline cache** directory.

Then it launches the title. Nothing is installed system-wide; deleting
`$VIVA_HOME` removes every trace.

Overrides: `VIVA_PROTON`, `VIVA_LARP` (reuse an existing install and skip the
download), `VIVA_HOME`, `LARP_FRAME_RATE`, and `VIVA_NO_LAUNCH=1` (provision
only).

Prompts default to **keyboard**, so the title shows `Z`/`X` instead of
controller glyphs.

## Requirements

- x86-64 Linux, glibc >= 2.35 (Ubuntu 22.04+, Debian 12+, Fedora 35+)
- NVIDIA GPU with DXR tier 1.1 and a current driver
- Vulkan loader, `curl` or `wget`, `unzip`
- ~15 GB free for the prefix and cache, plus the game itself

First run downloads roughly **600 MB (Proton)** and **126 MB (LarpCity)**.
The first title start also verifies its pipelines, which takes a while; later
starts are faster.

## Why a harness at all

The native runtime in `apps/vi-runtime` still does not present a frame — that
needs the Vulkan backend (`vi-vk`), which does not exist yet. The harness runs
the title today using Wine components, so the title can be played and measured
while the native path is built. It is a test vehicle, not the product.

## Measured on the reference node

RTX 3090, AMD EPYC 7H12 under a 31-CPU quota:

```
26 fps   38.2 ms/frame   5,017 draws/frame
22 fps   45.9 ms/frame   3,861 draws/frame
```

A normal desktop should do better: this pod denies unprivileged user namespaces,
blocks `futex_waitv` with seccomp (so Wine fsync cannot work), caps the CPU, and
serves assets from network storage. Details in `docs/PERF.md`.

## Contents

`vi-runtime`, `larp-tools`, `scripts/` (the `viva` launcher plus the harness and
benchmark helpers and `restore-local.sh`), README, LICENSE, CREDITS, and the
docs (`HARNESS.md`, `PERF.md`, `B1-LOG.md`).

No game files are included. Supply your own lawful copy.

GPL-3.0-or-later. Derived from VIctory and larp/LarpCity; see `CREDITS.md`.
