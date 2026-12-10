#!/bin/bash
# restore-HAVEN.sh - bring the machine back to the verified-working setup.
#
# HAVEN is the configuration that ran the title past the cutscene that had
# crashed ~10 times in a row. It is the known-good fallback: whenever an
# experiment breaks something, run this and you are back to a playable build.
#
#   /home/tendai/run/restore-HAVEN.sh          # restore files and launch
#   /home/tendai/run/restore-HAVEN.sh --files  # restore files only, do not launch
set -u

H=${HAVEN_HOME:-/home/tendai/run/profiles/HAVEN}
D=/home/tendai/run/pfx/drive_c/users/steamuser/AppData/Local/larp/data/7952987A
LARP=/home/tendai/run/Larp

[ -d "$H" ] || { echo "HAVEN profile missing: $H" >&2; exit 1; }

echo "[HAVEN] restoring title settings"
mkdir -p "$D"
cp -f "$H/settings.ini"  "$D/settings.ini"
cp -f "$H/options.ini"   "$LARP/options.ini"
cp -f "$H/controls.ini"  "$LARP/controls.ini"

if [ "${1:-}" = "--files" ]; then
  echo "[HAVEN] files restored (not launching)"
  exit 0
fi

# stop whatever is running
for p in $(ps -eo pid,args | awk '/larp[.]exe run/ && !/awk/ {print $1}'); do kill "$p" 2>/dev/null; done
sleep 5
for p in $(ps -eo pid,args | awk '/larp[.]exe run/ && !/awk/ {print $1}'); do kill -9 "$p" 2>/dev/null; done
/home/tendai/run/GE-Proton11-17-x86_64/files/bin/wineserver -k 2>/dev/null
sleep 2

echo "[HAVEN] launching with the verified configuration"
exec /home/tendai/run/run-stable.sh
