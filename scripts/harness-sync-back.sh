#!/bin/bash
# Push the local runtime state that matters (saves, settings, controls) back to
# the persistent copy on /workspace, so a pod restart loses nothing.
set -u
L=/home/tendai/run/pfx/drive_c/users/steamuser/AppData/Local/larp
P=/workspace/VI/proton-pfx/drive_c/users/steamuser/AppData/Local/larp
mkdir -p "$P"
rsync -a --delete "$L/data/" "$P/data/" 2>/dev/null || cp -a "$L/data/." "$P/data/"
for f in controls.ini options.ini; do
  [ -f "/home/tendai/run/larp/$f" ] && cp -a "/home/tendai/run/larp/$f" "/workspace/VI/larp130/Larp/$f"
done
echo "synced $(date -u +%H:%M:%S)"
