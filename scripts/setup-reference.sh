#!/usr/bin/env bash
# Populate reference/7kaa/data (git-ignored) from a local 7kaa 2.15.7 release folder or tarball.
# Usage: scripts/setup-reference.sh <path-to-7kaa-2.15.7-folder-or-tar.xz>
# Source: https://sourceforge.net/projects/skfans (GPL release by the 7kfans project).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="${1:?path to 7kaa-2.15.7 folder or tarball}"
DEST="$ROOT/reference/7kaa/data"
mkdir -p "$DEST"
if [[ -d "$SRC" ]]; then
  rsync -a "$SRC/data/" "$DEST/"
else
  tar -xf "$SRC" -C "$DEST" --strip-components=2 '*/data/'
fi
test -f "$DEST/RESOURCE/STD.SET" && echo "Game data ready in $DEST"
