#!/bin/bash
# bench-options.sh LABEL KEY VALUE
# Set a key in the title's options.ini (read at each launch), run bench, restore.
set -u
LABEL=$1; KEY=$2; VALUE=$3
INI=/home/tendai/run/Larp/options.ini
BAK=/home/tendai/run/options.ini.benchbak

[ -f "$BAK" ] || cp "$INI" "$BAK"
cp "$BAK" "$INI"

python3 - "$INI" "$KEY" "$VALUE" <<'PY'
import re, sys
p, key, val = sys.argv[1:4]
s = open(p).read()
new = re.sub(rf"(?m)^{re.escape(key)}\s*=.*$", f"{key} = {val}", s, count=1)
if new == s:
    sys.exit(f"key not found: {key}")
open(p, "w").write(new)
PY

grep -nE "^${KEY} " "$INI"
/home/tendai/run/bench.sh "$LABEL"
cp "$BAK" "$INI"
