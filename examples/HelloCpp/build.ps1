# Usage: .\build.ps1 [-o "<Scrap Mechanic>\Mods\HelloCpp"]
# Needs clang (LLVM) and CMake with a C++ compiler on PATH.
$ErrorActionPreference = "Stop"
$Here = $PSScriptRoot
$Root = (Resolve-Path "$Here\..\..").Path

$Sources = Get-ChildItem "$Here\src" -Recurse -Filter *.cpp | ForEach-Object { $_.FullName }
clang++ --target=wasm32-unknown-unknown -std=c++20 -O2 -nostdlib `
    -fno-exceptions -fno-rtti -fno-threadsafe-statics `
    "-Wl,--no-entry" "-Wl,--gc-sections" `
    -I "$Root\sdk\cpp" -o "$Here\mod\Scripts\hellocpp.wasm" $Sources
if ($LASTEXITCODE) { exit $LASTEXITCODE }

cmake -S "$Root\sdk\builder" -B "$Root\sdk\builder\build" | Out-Null
if ($LASTEXITCODE) { exit $LASTEXITCODE }
cmake --build "$Root\sdk\builder\build" --config Release | Out-Null
if ($LASTEXITCODE) { exit $LASTEXITCODE }
& "$Root\sdk\builder\build\atl-build.exe" "$Here\mod" @args
exit $LASTEXITCODE
