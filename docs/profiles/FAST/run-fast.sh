#!/bin/bash
# FAST profile: the fast-but-unstable configuration.
# Highest frame rate, but the GPU runaway burst DOES occur at the plane/cloud
# cutscene and the title dies there. Use HAVEN (run-stable.sh) to get past it.
set -u
export LARP_OPT_LIST_REUSE=0
exec /home/tendai/run/run.sh "$@"
