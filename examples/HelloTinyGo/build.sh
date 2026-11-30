#!/bin/sh
# Usage: ./build.sh [-o "<Scrap Mechanic>/Mods/HelloTinyGo"]
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)

cd "$HERE"
tinygo build -target=wasm-unknown -gc=conservative -scheduler=none \
    -o mod/Scripts/hellotinygo.wasm .

cmake -S "$ROOT/sdk/builder" -B "$ROOT/sdk/builder/build" >/dev/null
cmake --build "$ROOT/sdk/builder/build" >/dev/null
"$ROOT/sdk/builder/build/atl-build" "$HERE/mod" "$@"
