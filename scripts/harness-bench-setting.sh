#!/bin/bash
# bench-setting.sh LABEL KEY=VALUE [KEY=VALUE ...]
# Set values in the layer's settings.ini (applied at next start), run bench,
# then restore the original file.
set -u
LABEL=$1; shift
D=/home/tendai/run/pfx/drive_c/users/steamuser/AppData/Local/larp/data/7952987A
INI=$D/settings.ini
BAK=/home/tendai/run/settings.ini.benchbak

[ -f "$BAK" ] || cp "$INI" "$BAK"
cp "$BAK" "$INI"

python3 - "$INI" "$@" <<'PY'
import re, sys
p, pairs = sys.argv[1], sys.argv[2:]
s = open(p).read()
for pair in pairs:
    key, val = pair.split("=", 1)
    new = re.sub(rf"(?m)^{re.escape(key)}\s*=.*$", f"{key} = {val}", s, count=1)
    if new == s:
        sys.exit(f"key not found: {key}")
    s = new
open(p, "w").write(s)
PY

grep -nE "^($(printf '%s|' "$@" | sed 's/|=.*//;s/|$//;s/=[^|]*//g'))" "$INI" 2>/dev/null || true
for pair in "$@"; do grep -nE "^${pair%%=*} " "$INI"; done
/home/tendai/run/bench.sh "$LABEL"
cp "$BAK" "$INI"
