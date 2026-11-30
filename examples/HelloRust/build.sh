#!/bin/sh
# Usage: ./build.sh [-o "<Scrap Mechanic>/Mods/HelloRust"]
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)

cargo build --release --target wasm32-unknown-unknown --manifest-path "$HERE/Cargo.toml"
cp "$HERE/target/wasm32-unknown-unknown/release/hello_rust.wasm" "$HERE/mod/Scripts/hellorust.wasm"

cmake -S "$ROOT/sdk/builder" -B "$ROOT/sdk/builder/build" >/dev/null
cmake --build "$ROOT/sdk/builder/build" >/dev/null
"$ROOT/sdk/builder/build/atl-build" "$HERE/mod" "$@"
