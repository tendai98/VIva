# Test harness (Wine components, no Proton runtime)

The title runs on this pod through **Proton's Wine + vkd3d-proton + DXVK's
dxgi**, without Proton's pressure-vessel runtime (the pod denies user
namespaces). This is a test harness, not the native runtime.

## Why local disk

`/workspace` on this pod is **network storage** (MooseFS). The title streams a
209 GB asset set and the layer keeps ~55,000 small pipeline-cache files, so
running from the network mount is measurably slower. The runtime therefore
lives on local disk and `/workspace` keeps the persistent master copy.

```
/home/tendai/run/game              title install (local copy of /workspace/VI/game/game)
/home/tendai/run/Larp              LarpCity v1.3.0 (local copy)
/home/tendai/run/pfx               Wine prefix, saves live here (local copy)
/home/tendai/run/GE-Proton11-17-x86_64   Proton (local copy)
/home/tendai/larp-cache/pipelines  pipeline + shader cache (local)
```

Measured: local write 2.8 GB/s, `/workspace` sequential read 520 MB/s.

## Run

```sh
/home/tendai/run/run.sh                 # start the title
/home/tendai/run/run.sh LARP_CORES=8    # extra env as KEY=VALUE arguments
/home/tendai/run/abtest.sh LARP_CORES=8 # start, wait for a scene, report fps
/home/tendai/run/sync-back.sh           # push saves/settings back to /workspace
```

`run.sh` sets `WINEPREFIX`, `PATH` (Proton's bin), `LD_LIBRARY_PATH`,
`WINEDLLPATH`, `DISPLAY=:1`, `VKD3D_CONFIG=dxr`,
`LARP_PIPELINE_CACHE_DIR=/home/tendai/larp-cache/pipelines`, and runs:

```sh
wine larp.exe run "Z:\\home\\tendai\\run\\game\\game_scarlett_master.exe" --execute
```

## Key setup

1. Prefix initialised with Proton's own `wine wineboot -u`.
2. In `$WINEPREFIX/drive_c/windows/system32` (and `Larp/bin`):
   - `dxgi.dll` from **DXVK** (`files/lib/wine/dxvk/x86_64-windows`)
   - `d3d12.dll`, `d3d12core.dll` from **vkd3d-proton**
   - `d3dcompiler_47.dll`, `libvkd3d-*.dll` from Proton's `default_pfx`
3. DLL overrides force those natives:
   `dxgi=n,b;d3d12=n,b;d3d12core=n,b`.

## Important

- **Do not change the upscaler.** It invalidates the whole pipeline set
  (60,620 -> 83,518 entries) and costs hours of re-translation.
- First run after a cache change translates shaders; later starts are fast.
- Access: VNC `213.192.2.116:40054` (display `:1`), noVNC
  `http://213.192.2.116:40058/vnc.html`, password `quark600`.
  The title's window is titled `Americas | LarpCity …`.
