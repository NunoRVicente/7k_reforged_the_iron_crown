#!/usr/bin/env bash
# Run the instrumented C++ reference headless: an all-AI game from a seed.
# Usage: scripts/run-reference.sh <seed> <days> <save-every-days> <out-dir>
# Writes <out-dir>/trace.txt (one line per frame) and <out-dir>/IC_Dnnnnn.SAV snapshots.
# SKCONFIG isolates the run from the user's own 7kaa profile (saves, CONFIG.DAT).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SEED="$1"; DAYS="$2"; EVERY="$3"; OUT="$4"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
if [[ -n "${IC_CONFIG_DAT:-}" ]]; then cp "$IC_CONFIG_DAT" "$OUT/CONFIG.DAT"; fi
SKCONFIG="$OUT" SKDATA="$ROOT/reference/7kaa/data" \
SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy \
IC_TRACE="$OUT/trace.txt" IC_MAX_DAYS="$DAYS" IC_SAVE_EVERY="$EVERY" \
  "$ROOT/reference/build-native/src/7kaa" -demo -noif -rnd "$SEED" -speed 99 > "$OUT/stdout.log" 2>&1
echo "$OUT: $(wc -l < "$OUT/trace.txt") frames"
