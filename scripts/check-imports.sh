#!/usr/bin/env bash
# Fails if a bot component imports anything a zaun-host does not provide: only the
# `zaun:bot/*` interfaces and the minimal WASI 0.2 the host links (clocks, random, cli
# streams, io, and the empty filesystem the Rust standard library asks for).
# Usage: scripts/check-imports.sh component.wasm...
set -euo pipefail

allowed='^(zaun:bot/|wasi:(cli|io|clocks|random|filesystem)/)'
status=0
for wasm in "$@"; do
  imports=$(wasm-tools component wit "$wasm" | sed -n 's/^ *import \([^;]*\);.*/\1/p')
  bad=$(printf '%s\n' "$imports" | grep -Ev "$allowed" | grep -v '^$' || true)
  if [ -n "$bad" ]; then
    echo "::error file=$wasm::imports the host does not provide:"
    printf '%s\n' "$bad" | sed 's/^/  /'
    status=1
  else
    echo "$wasm: $(printf '%s\n' "$imports" | grep -c .) imports, all provided"
  fi
done
exit "$status"
