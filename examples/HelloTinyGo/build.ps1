# Usage: .\build.ps1 [-o "<Scrap Mechanic>\Mods\HelloTinyGo"]
# Needs TinyGo and CMake with a C++ compiler on PATH.
$ErrorActionPreference = "Stop"
$Here = $PSScriptRoot
$Root = (Resolve-Path "$Here\..\..").Path

Push-Location $Here
tinygo build -target=wasm-unknown -gc=conservative -scheduler=none `
    -o mod\Scripts\hellotinygo.wasm .
$code = $LASTEXITCODE
Pop-Location
if ($code) { exit $code }

cmake -S "$Root\sdk\builder" -B "$Root\sdk\builder\build" | Out-Null
if ($LASTEXITCODE) { exit $LASTEXITCODE }
cmake --build "$Root\sdk\builder\build" --config Release | Out-Null
if ($LASTEXITCODE) { exit $LASTEXITCODE }
& "$Root\sdk\builder\build\atl-build.exe" "$Here\mod" @args
exit $LASTEXITCODE
