#!/bin/bash
# Rebuild the local-disk runtime from the persistent master on /workspace.
# The container's overlay is ephemeral, so after a pod restart run this once.
#
#   /workspace/VI/restore-local.sh            # everything
#   /workspace/VI/restore-local.sh cache      # only the pipeline cache
set -u

SRC=/workspace/VI
RUN=/home/tendai/run
CACHE=/home/tendai/larp-cache/pipelines
SHM=/dev/shm/larp-pipelines
WHAT=${1:-all}

copy() { # copy <from> <to>
  mkdir -p "$2"
  echo "  $(du -sh "$1" 2>/dev/null | cut -f1) -> $2"
  tar -cf - -C "$1" . 2>/dev/null | tar -xf - -C "$2"
}

case "$WHAT" in
  cache)
    copy "$SRC/proton-pfx/drive_c/users/steamuser/AppData/Local/larp/cache/pipelines" "$CACHE"
    ;;
  all)
    echo "== game (209 GB, this is the slow one) =="
    copy "$SRC/game/game" "$RUN/game"
    echo "== proton =="
    mkdir -p "$RUN"; tar -cf - -C "$SRC/proton" GE-Proton11-17-x86_64 2>/dev/null | tar -xf - -C "$RUN"
    echo "== larpcity =="
    tar -cf - -C "$SRC/larp130" Larp 2>/dev/null | tar -xf - -C "$RUN"
    echo "== wine prefix (saves included, pipeline cache excluded) =="
    mkdir -p "$RUN/pfx"
    tar -cf - --exclude="drive_c/users/steamuser/AppData/Local/larp/cache" \
        -C "$SRC/proton-pfx" . 2>/dev/null | tar -xf - -C "$RUN/pfx"
    echo "== pipeline cache =="
    copy "$SRC/proton-pfx/drive_c/users/steamuser/AppData/Local/larp/cache/pipelines" "$CACHE"
    ;;
  *) echo "usage: $0 [all|cache]"; exit 1 ;;
esac

# stage the cache in RAM when there is room (fast startup, volatile)
if [ -d "$CACHE" ] && [ "$(df --output=avail -k /dev/shm | tail -1)" -gt 8000000 ]; then
  rm -rf "$SHM"; mkdir -p "$SHM"
  cp -a "$CACHE/." "$SHM/" && echo "cache staged in /dev/shm"
fi

echo
echo "restored. start with:  $RUN/run.sh"
echo "push saves back with:  $RUN/sync-back.sh"
