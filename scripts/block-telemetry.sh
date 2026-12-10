#!/bin/bash
# Block the title's crash reporter (Backtrace) from uploading crash dumps.
# The title itself posts to submit.backtrace.io; the layer has no switch for it,
# so this points the hostnames at localhost.
#
#   sudo ./block-telemetry.sh          # apply
#   sudo ./block-telemetry.sh --undo   # remove
set -u
HOSTS=/etc/hosts
MARK="# viva: title crash reporter"

if [ "${1:-}" = "--undo" ]; then
  sed -i "/$MARK/d; /submit\.backtrace\.io/d; /^127\.0\.0\.1 backtrace\.io$/d" "$HOSTS"
  echo "removed the telemetry block from $HOSTS"
  exit 0
fi

if [ "$(id -u)" -ne 0 ]; then
  echo "needs root: sudo $0" >&2
  exit 1
fi

grep -q "submit.backtrace.io" "$HOSTS" && { echo "already blocked"; exit 0; }

{
  echo "$MARK"
  echo "127.0.0.1 submit.backtrace.io"
  echo "127.0.0.1 backtrace.io"
} >> "$HOSTS"

echo "blocked:"
getent hosts submit.backtrace.io || echo "  (no DNS answer - good)"
