#!/bin/bash
# Known-good launch profile (verified running 2026-12-10).
#
# The title got past the cutscene that had crashed ~10 times in a row with this
# configuration. The only functional difference from the failing runs is
# LARP_CARD_TIMES=1, which adds per-frame GPU timing work to the submission
# path. See docs/WORKAROUND.md for what that implies.
set -u
export LARP_CARD_TIMES=1
export LARP_SHADER_NAMES=1

exec /home/tendai/run/run.sh "$@"
