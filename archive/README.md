# Session archive — 2026-12-11

Everything from the GPU-hang investigation, so it survives the pod being
released. `main` holds the docs and scripts; this branch holds the heavy
artefacts that are not normally committed.

## What is here

| Path | Contents |
|---|---|
| `builds/` | every `larp.exe` built during the investigation, plus the diagnostic stub replacement and SHA-256 sums |
| `src/` | git bundle of the LarpCity source with our branches: upstream `main`, `debug/skip-programs` (the `LARP_SKIP_PROGRAMS` hook), `build/main-plane` |
| `logs/` | compressed evidence: crash traces, `nvidia-smi dmon` GPU traces, skip tests |
| `session/` | title settings, `options.ini`, `controls.ini` and launchers at the end of the session |

## Builds

| File | What it is |
|---|---|
| `larp-v1.3.0-stock.exe` | the official v1.3.0 binary (SHA-256 `486050ec…`, matches the published build) |
| `larp-main.exe` | built from upstream `main` `d8d21dec` — contains #3531 ("guard plane-shot idle LDS reads"); still hangs here |
| `larp-diag.exe` | `--profile diag --features diagnostics`: loop report active, readback buffers for `WaterTarget` |
| `larp-skip.exe` | `debug/skip-programs`: `LARP_SKIP_PROGRAMS=<hashes>` drops named programs through the existing "does not translate, draws dropped" path |
| `stub-1f1fbd86759b3da2.compute.dxil` | the actual stub: a no-op replacement for the projected-decal classification pass, interface preserved. Drop it into `Larp/bin/shader-replace/` beside a stock build |
| `larp-stub.exe` | same binary as stock — the stub is the `.dxil` above, not the exe |

## Restoring the source

```sh
git clone <bundle> larp-src
cd larp-src
git checkout main            # or debug/skip-programs, build/main-plane
```

Build on Linux (Windows target):

```sh
rustup target add x86_64-pc-windows-msvc
cargo install cargo-xwin --locked
# clang-cl >= 19, llvm-ar 19, dxc (DXC=<path>)
cargo xwin build --target x86_64-pc-windows-msvc --release -p larp
```

## State of the investigation

The hang is the "plane shot" from upstream issue #1072. `main` with #3531 still
hangs here; the unmerged raw-load guard is the remaining suspect. See
`docs/CRASHES.md` on `main` and
https://github.com/larpcity/larp/issues/5809 for the full evidence and the
upstream conversation.

`docs/WORKAROUND.md` and `docs/profiles/HAVEN` describe the one configuration
that runs the title past that cutscene.
