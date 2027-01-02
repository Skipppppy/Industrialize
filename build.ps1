$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

Write-Host "Building Industrialize..."
cargo build --release --workspace
if ($LASTEXITCODE -ne 0) { throw "Cargo build failed" }

$_dist = Join-Path $PSScriptRoot "dist/Industrialize"
$_release = Join-Path $PSScriptRoot "target/release"

if (Test-Path $_dist) {
    Remove-Item $_dist -Recurse -Force
}

New-Item -ItemType Directory -Force -Path "$_dist/foundation/lib" | Out-Null
New-Item -ItemType Directory -Force -Path "$_dist/modification/industrialize" | Out-Null
New-Item -ItemType Directory -Force -Path "$_dist/profiles" | Out-Null

$_launcher = Join-Path $_release "launcher.exe"
$_foundation = Join-Path $_release "foundation.dll"
$_mod = Join-Path $_release "industrialize.dll"
$_config_path = Join-Path $PSScriptRoot "config.toml"

if (!(Test-Path $_launcher)) { throw "launcher.exe not found" }
if (!(Test-Path $_foundation)) { throw "foundation.dll not found" }
if (!(Test-Path $_mod)) { throw "industrialize.dll not found" }

if (!(Test-Path $_config_path)) {
    $_config_contents = "[graphics]`nwidth = 1280`nheight = 720`nfullscreen = false`nfps_limit = 0`nbrightness = 100`nantialiasing = 2`n"
    $_utf8 = [System.Text.UTF8Encoding]::new($false)
    [System.IO.File]::WriteAllText($_config_path, $_config_contents, $_utf8)
}

Copy-Item $_launcher $_dist
Copy-Item $_foundation "$_dist/foundation/"
Copy-Item $_mod "$_dist/modification/industrialize/"
Copy-Item "industrialize/mod.toml" "$_dist/modification/industrialize/"
Copy-Item $_config_path $_dist

Get-ChildItem $_release -Filter "*.dll" | Where-Object {
    $_.Name -ne "foundation.dll" -and $_.Name -ne "industrialize.dll"
} | ForEach-Object {
    Copy-Item $_.FullName "$_dist/foundation/lib/"
}

if (Test-Path "industrialize/assets") {
    Copy-Item "industrialize/assets" "$_dist/modification/industrialize/" -Recurse
}

Write-Host "Build completed: $_dist"