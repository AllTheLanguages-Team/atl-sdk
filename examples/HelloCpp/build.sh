#!/bin/sh
# Usage: ./build.sh [-o "<Scrap Mechanic>/Mods/HelloCpp"]
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)

clang++ --target=wasm32-unknown-unknown -std=c++20 -O2 -nostdlib \
    -fno-exceptions -fno-rtti -fno-threadsafe-statics \
    -Wl,--no-entry -Wl,--gc-sections \
    -I "$ROOT/sdk/cpp" -o "$HERE/mod/Scripts/hellocpp.wasm" \
    "$HERE"/src/*.cpp "$HERE"/src/*/*.cpp

cmake -S "$ROOT/sdk/builder" -B "$ROOT/sdk/builder/build" >/dev/null
cmake --build "$ROOT/sdk/builder/build" >/dev/null
"$ROOT/sdk/builder/build/atl-build" "$HERE/mod" "$@"
