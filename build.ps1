$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

Write-Host "Building Industrialize..."
cargo build --release --workspace
if ($LASTEXITCODE -ne 0) { throw "Cargo build failed" }

$dist = Join-Path $PSScriptRoot "dist/Industrialize"
$release = Join-Path $PSScriptRoot "target/release"

if (Test-Path $dist) {
    Remove-Item $dist -Recurse -Force
}

New-Item -ItemType Directory -Force -Path "$dist/foundation/lib" | Out-Null
New-Item -ItemType Directory -Force -Path "$dist/modification/industrialize" | Out-Null
New-Item -ItemType Directory -Force -Path "$dist/profiles" | Out-Null

$launcher = Join-Path $release "launcher.exe"
$foundation = Join-Path $release "foundation.dll"
$mod = Join-Path $release "industrialize.dll"

if (!(Test-Path $launcher)) { throw "launcher.exe not found" }
if (!(Test-Path $foundation)) { throw "foundation.dll not found" }
if (!(Test-Path $mod)) { throw "industrialize.dll not found" }

Copy-Item $launcher $dist
Copy-Item $foundation "$dist/foundation/"
Copy-Item $mod "$dist/modification/industrialize/"
Copy-Item "industrialize/mod.toml" "$dist/modification/industrialize/"

Get-ChildItem $release -Filter "*.dll" | Where-Object {
    $_.Name -ne "foundation.dll" -and $_.Name -ne "industrialize.dll"
} | ForEach-Object {
    Copy-Item $_.FullName "$dist/foundation/lib/"
}

if (Test-Path "industrialize/assets") {
    Copy-Item "industrialize/assets" "$dist/modification/industrialize/" -Recurse
}

if (Test-Path "config.toml") {
    Copy-Item "config.toml" $dist
}

Write-Host "Build completed: $dist"