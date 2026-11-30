# Usage: .\build.ps1 [-o "<Scrap Mechanic>\Mods\HelloRust"]
# Needs rustup's wasm32-unknown-unknown target and CMake with a C++ compiler on PATH.
$ErrorActionPreference = "Stop"
$Here = $PSScriptRoot
$Root = (Resolve-Path "$Here\..\..").Path

cargo build --release --target wasm32-unknown-unknown --manifest-path "$Here\Cargo.toml"
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Copy-Item "$Here\target\wasm32-unknown-unknown\release\hello_rust.wasm" "$Here\mod\Scripts\hellorust.wasm"

cmake -S "$Root\sdk\builder" -B "$Root\sdk\builder\build" | Out-Null
if ($LASTEXITCODE) { exit $LASTEXITCODE }
cmake --build "$Root\sdk\builder\build" --config Release | Out-Null
if ($LASTEXITCODE) { exit $LASTEXITCODE }
& "$Root\sdk\builder\build\atl-build.exe" "$Here\mod" @args
exit $LASTEXITCODE
