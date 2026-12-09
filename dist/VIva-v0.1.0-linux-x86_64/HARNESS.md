# VNC test harness (Wine components, no Proton runtime)

The title runs on this pod through **Proton's Wine + vkd3d-proton + DXVK's
dxgi**, without Proton's pressure-vessel runtime (the pod denies user
namespaces). This is a test harness, not the native runtime.

## What is where

| Path | What |
|---|---|
| `/workspace/VI/proton/GE-Proton11-17-x86_64` | GE-Proton 11-17 (provides `wine`, vkd3d-proton, DXVK) |
| `/workspace/VI/proton-pfx` | Wine prefix, initialised with Proton's wine |
| `/workspace/VI/larp130/Larp` | LarpCity v1.3.0 Windows NVIDIA build |
| `/workspace/VI/game/game` | installed title |

## Key setup

1. Prefix made with Proton's `wine wineboot -u`.
2. In `$WINEPREFIX/drive_c/windows/system32` (and `Larp/bin`):
   - `dxgi.dll` from **DXVK** (`files/lib/wine/dxvk/x86_64-windows`)
   - `d3d12.dll`, `d3d12core.dll` from **vkd3d-proton**
   - `d3dcompiler_47.dll`, `libvkd3d-*.dll` from Proton's `default_pfx`
3. DLL overrides force those natives:
   `dxgi=n,b;d3d12=n,b;d3d12core=n,b`.

## Run

```sh
/workspace/VI/run-harness.sh
```

It sets `WINEPREFIX`, `PATH` (Proton's bin), `LD_LIBRARY_PATH`,
`WINEDLLPATH`, `DISPLAY=:1`, `VKD3D_CONFIG=dxr`, and runs:

```sh
wine larp.exe run "Z:\workspace\VI\game\game\game_scarlett_master.exe" --execute
```

## Access

- VNC: `213.192.2.116:40054` (display `:1`, XFCE)
- Browser: `http://213.192.2.116:40058/vnc.html?autoconnect=1&resize=scale`
- The title's window is titled `Americas | LarpCity …`.

## Notes

- First run translates shaders (slow, can take a long time). Later starts use
  the cache in the `Larp` folder.
- This route is for testing; the native Linux runtime in this repo remains the
  product.
