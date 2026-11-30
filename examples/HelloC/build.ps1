# Usage: .\build.ps1 [-o "<Scrap Mechanic>\Mods\HelloC"]
# Needs clang (LLVM) and CMake with a C++ compiler on PATH.
$ErrorActionPreference = "Stop"
$Here = $PSScriptRoot
$Root = (Resolve-Path "$Here\..\..").Path

clang --target=wasm32-unknown-unknown -std=c11 -O2 -nostdlib `
    "-Wl,--no-entry" "-Wl,--gc-sections" `
    -I "$Root\sdk\c" -o "$Here\mod\Scripts\hello.wasm" "$Here\src\hello.c"
if ($LASTEXITCODE) { exit $LASTEXITCODE }

cmake -S "$Root\sdk\builder" -B "$Root\sdk\builder\build" | Out-Null
if ($LASTEXITCODE) { exit $LASTEXITCODE }
cmake --build "$Root\sdk\builder\build" --config Release | Out-Null
if ($LASTEXITCODE) { exit $LASTEXITCODE }
& "$Root\sdk\builder\build\atl-build.exe" "$Here\mod" @args
exit $LASTEXITCODE
