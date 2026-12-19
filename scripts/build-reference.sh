#!/usr/bin/env bash
# Build the C++ reference (7kaa 2.15.7) natively.
# macOS: brew install sdl2-compat enet openal-soft
# Linux: apt install libsdl2-dev libenet-dev libopenal-dev
# Flags: no FMA contraction, so float results match the Rust port's IEEE f32 operations.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BUILD="$ROOT/reference/build-native"
mkdir -p "$BUILD"
cd "$BUILD"

CPPFLAGS_EXTRA=""
LDFLAGS_EXTRA=""
if [[ "$(uname)" == "Darwin" ]]; then
  OAL="$(brew --prefix openal-soft)"
  ENET="$(brew --prefix enet)"
  export PKG_CONFIG_PATH="$OAL/lib/pkgconfig:$ENET/lib/pkgconfig:${PKG_CONFIG_PATH:-}"
  CPPFLAGS_EXTRA="-I$OAL/include"
  LDFLAGS_EXTRA="-L$OAL/lib"
fi

if [[ ! -f Makefile ]]; then
  # relative path: autoconf rejects absolute source paths that contain spaces
  ../7kaa/configure --disable-nls \
    CPPFLAGS="$CPPFLAGS_EXTRA" LDFLAGS="$LDFLAGS_EXTRA" \
    CXXFLAGS="-O2 -g -ffp-contract=off ${EXTRA_CXXFLAGS:-}"
fi
make -j"$(sysctl -n hw.ncpu 2>/dev/null || nproc)"
echo "Built: $BUILD/src/7kaa"
