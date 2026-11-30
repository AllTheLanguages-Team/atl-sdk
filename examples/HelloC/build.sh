#!/bin/sh
# Usage: ./build.sh [-o "<Scrap Mechanic>/Mods/HelloC"]
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)

clang --target=wasm32-unknown-unknown -std=c11 -O2 -nostdlib \
    -Wl,--no-entry -Wl,--gc-sections \
    -I "$ROOT/sdk/c" -o "$HERE/mod/Scripts/hello.wasm" "$HERE/src/hello.c"

cmake -S "$ROOT/sdk/builder" -B "$ROOT/sdk/builder/build" >/dev/null
cmake --build "$ROOT/sdk/builder/build" >/dev/null
"$ROOT/sdk/builder/build/atl-build" "$HERE/mod" "$@"
