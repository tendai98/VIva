# Credits

**v6-engine** is a native Linux compatibility runtime for the Xbox Series
build of a title the user supplies. Throughout this repository the game is
referred to as **[Title]**.

This project stands on a large body of open-source work. The components below
were used as code, as a base, or as a direct reference.

## Base layer

- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and
  contributors — the original compatibility layer. Licensed
  GPL-3.0-or-later.
- **[larp / LarpCity](https://github.com/gamingwithhomie/larp)** by
  gamingwithhomie / LarpCity and contributors — the fork this repository's
  runtime derives from. Licensed GPL-3.0-or-later.

## Components and references

- **[XCL](https://github.com/ivall/xcl)** by ivall and contributors
  (GPL-2.0-only) — reference for platform behaviour.
- **[Darner](https://github.com/tyr0nsur/Darner)** by TrustNo1 and
  contributors (GPL-3.0) — mouse/keyboard and controller input design.
- **[Leonida](https://github.com/avivetech/Leonida)** (GPL-3.0) — reference for
  Xbox D3D12 → Vulkan translation, RDNA2 → SPIR-V, and the GDK runtime slot
  tables.
- **[VIctory-xmem](https://github.com/lobomfz/VIctory-xmem)** (GPL-3.0) —
  Linux/Proton bring-up, unified-memory model, ray-tracing parity tooling.
- **[WineGDK](https://github.com/Weather-OS/WineGDK)** (LGPL-2.1) — GDK
  (`xgameruntime`) reference, including XThreading/XNetworking.
- **[ScarlettX](https://github.com/Freminet/ScarlettX)** — clean-room GDK
  reference (see its repository for licensing).
- **[vilauncher](https://github.com/dazacode/vilauncher)** (GPL-3.0) — Tauri 2
  launcher design used as the basis for `apps/vi-launcher`.

## Vendored / linked third-party libraries

- **AMD FidelityFX SDK** — MIT licence.
- **dxil-spirv** — MIT licence.
- **zlib** — zlib licence (system zlib, used for DirectStorage ZLIB requests).
- **SDL3** — zlib licence (planned input backend).
- Rust crates as pinned in `Cargo.lock`; see each crate's licence.

## Notices

- This repository contains **no game files, code, assets, keys or dumps**. You
  must supply your own lawfully obtained copy of [Title].
- v6-engine is not affiliated with or endorsed by the title's developer,
  publisher, or any console manufacturer.
- The runtime is licensed GPL-3.0-or-later; see `LICENSE`.
