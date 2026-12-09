#!/bin/bash
# bench.sh LABEL [ENV=VAL ...]
#
# Reliable A/B measurement:
#  - drops created-pipelines.bin first so the start verifies ~60k not ~84k entries
#  - samples once a scene is up
#  - discards samples taken during a scene change (draw count jump) and the
#    first seconds after control is handed over
#  - reports median of the clean samples
set -u
LABEL=$1; shift
export DISPLAY=:1 XAUTHORITY=/home/tendai/.Xauthority
LOG=/home/tendai/run/bench.log
G=/home/tendai/run/gpu.txt
CACHE=${LARP_PIPELINE_CACHE_DIR:-/dev/shm/larp-pipelines}

[ -d "$CACHE" ] && rm -f "$CACHE/created-pipelines.bin"

for p in $(ps -eo pid,args | awk '/larp[.]exe run/ && !/awk/ {print $1}'); do kill $p 2>/dev/null; done
sleep 8
for p in $(ps -eo pid,args | awk '/larp[.]exe run/ && !/awk/ {print $1}'); do kill -9 $p 2>/dev/null; done
/home/tendai/run/GE-Proton11-17-x86_64/files/bin/wineserver -k 2>/dev/null
sleep 2

T0=$(date +%s)
LOG=$LOG /home/tendai/run/run.sh LARP_GPU_TIMING=1 "$@" >/dev/null
for i in $(seq 1 240); do
  grep -q "the title gets its input" $LOG 2>/dev/null && break
  sleep 4
done
LOAD=$(( $(date +%s) - T0 ))

W=$(xdotool search --name Americas | head -1)
draws() { xdotool getwindowname $W 2>/dev/null | grep -oE "[0-9]+ draws" | tr -dc 0-9; }

for i in $(seq 1 120); do
  d=$(draws)
  [ -n "$d" ] && [ "$d" -gt 500 ] && break
  [ -n "$d" ] && [ "$d" -lt 60 ] && xdotool key --clearmodifiers Return
  sleep 4
done

# warm up: ignore the first seconds after the scene starts
sleep 6

: > "$G"
( for i in $(seq 1 45); do nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits >> "$G" 2>/dev/null; sleep 1; done ) &
GPID=$!
for i in $(seq 1 45); do xdotool getwindowname $W; sleep 1; done \
  | sed -n 's/.* \([0-9.]*\) fps \([0-9.]*\) ms\/frame \([0-9]*\) draws.*/\1 \2 \3/p' > /tmp/bench.raw
wait $GPID 2>/dev/null

# drop samples whose draw count differs from the previous by >12% (scene change)
awk 'NR==1{print; pd=$3; next} { if (pd>0 && ($3-pd<=pd*0.12) && (pd-$3<=pd*0.12)) print; pd=$3 }' \
  /tmp/bench.raw > /tmp/bench.samples

GPU=$(awk '{s+=$1;n++} END{if(n)printf "%d",s/n; else printf "-"}' "$G")
N=$(wc -l < /tmp/bench.samples)
if [ "$N" -lt 3 ]; then echo "$LABEL  INSUFFICIENT CLEAN SAMPLES ($N of $(wc -l < /tmp/bench.raw)), load ${LOAD}s"; exit 0; fi

mf() { sort -n -k$1,$1 /tmp/bench.samples | awk -v n="$N" '{a[NR]=$'$1'} END{print a[int((n+1)/2)]}'; }
printf "%-14s %5.1f fps  %5.1f ms  %5d draws  gpu %3s%%  load %ss  (clean %s/%s)\n" \
  "$LABEL" "$(mf 1)" "$(mf 2)" "$(mf 3)" "$GPU" "$LOAD" "$N" "$(wc -l < /tmp/bench.raw)"
