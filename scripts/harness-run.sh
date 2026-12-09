#!/bin/bash
# Local-disk harness: Proton"s Wine + vkd3d-proton + DXVK dxgi.
# Cache defaults to RAM (/dev/shm) when present; master copy lives on /workspace.
set -u
P=${LARP_PROTON:-/home/tendai/run/GE-Proton11-17-x86_64}
export WINEPREFIX=${LARP_PFX:-/home/tendai/run/pfx}
export PATH="$P/files/bin:$PATH"
export LD_LIBRARY_PATH="$P/files/lib64:$P/files/lib"
export WINEDLLPATH="$P/files/lib/wine"
export WINEDEBUG=-all
export DISPLAY=${DISPLAY:-:1}
export XAUTHORITY=${XAUTHORITY:-/home/tendai/.Xauthority}
export VKD3D_CONFIG=dxr
export WINEDLLOVERRIDES="mscoree,mshtml=;dxgi=n,b;d3d12=n,b;d3d12core=n,b"
if [ -d /dev/shm/larp-pipelines ]; then
  export LARP_PIPELINE_CACHE_DIR=${LARP_PIPELINE_CACHE_DIR:-/dev/shm/larp-pipelines}
else
  export LARP_PIPELINE_CACHE_DIR=${LARP_PIPELINE_CACHE_DIR:-/home/tendai/larp-cache/pipelines}
fi
GAME_WIN=${LARP_GAME_WIN:-Z:\\home\\tendai\\run\\game\\game_scarlett_master.exe}
LARPDIR=${LARP_DIR:-/home/tendai/run/Larp}
LOG=${LOG:-/home/tendai/run/larp.log}
for kv in "$@"; do export "$kv"; done
cd "$LARPDIR/bin" || exit 1
if [ -n "${TASKSET_CPUS:-}" ]; then
  setsid -f taskset -c "$TASKSET_CPUS" "$P/files/bin/wine" larp.exe run "$GAME_WIN" --execute > "$LOG" 2>&1 < /dev/null
else
  setsid -f "$P/files/bin/wine" larp.exe run "$GAME_WIN" --execute > "$LOG" 2>&1 < /dev/null
fi
echo "started (log $LOG)"
