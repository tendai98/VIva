#!/bin/bash
# Start the title with optional env (KEY=VALUE args), drive it to the first real
# scene, and report a median frame rate. Used for A/B comparisons of the same
# intro scene.
set -u
export DISPLAY=:1 XAUTHORITY=/home/tendai/.Xauthority
LABEL=${LABEL:-run}

for p in $(ps -eo pid,args | awk '/larp[.]exe run/ && !/awk/ {print $1}'); do kill -9 "$p" 2>/dev/null; done
sleep 2
/home/tendai/run/GE-Proton11-17-x86_64/files/bin/wineserver -k 2>/dev/null
sleep 2

LOG=/home/tendai/run/measure.log /home/tendai/run/run.sh "$@" >/dev/null

title() { xdotool getwindowname "$(xdotool search --name Americas | head -1)" 2>/dev/null; }
draws() { title | sed -n 's/.* \([0-9]\+\) draws\/frame.*/\1/p'; }

# wait for the window
for i in $(seq 1 60); do sleep 3; [ -n "$(title)" ] && break; done

# advance through the account picker / splash while the frame is still trivial
sent=0
for i in $(seq 1 120); do
  d=$(draws)
  [ -n "$d" ] && [ "$d" -gt 800 ] && break
  if [ -n "$d" ] && [ "$d" -lt 60 ] && [ "$sent" -lt 6 ]; then
    xdotool key --clearmodifiers Return; sent=$((sent + 1))
  fi
  sleep 5
done

echo "$LABEL state: $(title)"
for i in $(seq 1 20); do title; sleep 1; done \
  | sed -n 's/.* \([0-9.]*\) fps \([0-9.]*\) ms\/frame \([0-9]*\) draws.*/\1 \2 \3/p' \
  | sort -n | awk -v L="$LABEL" '{f[NR]=$1;m[NR]=$2;d[NR]=$3} END{if(NR==0){print L": no samples"; exit} i=int((NR+1)/2); printf "%s RESULT %s fps  %s ms  %s draws  (min %s max %s, n=%d)\n", L, f[i], m[i], d[i], f[1], f[NR], NR}'
