use std::path::Path;
use std::process::Command as ProcessCommand;

pub(crate) fn _start_install(_archive: &Path) -> Result<(), String> {
    let _directory = std::env::current_exe()
        .map_err(|_error| _error.to_string())?
        .parent()
        .ok_or("Failed to locate launcher directory")?
        .to_path_buf();

    let _script = r#"
param(
    [string]$archivePath,
    [string]$installPath,
    [int]$parentPid
)

$ErrorActionPreference = "Stop"

$parent = Get-Process -Id $parentPid -ErrorAction SilentlyContinue
if ($parent) {
    $parent.WaitForExit()
}

$work = Join-Path $env:TEMP ("industrialize-update-" + [guid]::NewGuid().ToString("N"))
$stage = Join-Path $work "stage"
$backup = Join-Path $work "backup"

$launcherInstalled = $false
$gameInstalled = $false
$assetsInstalled = $false

$launcherBackedUp = $false
$gameBackedUp = $false
$assetsBackedUp = $false

$oldLauncher = Join-Path $installPath "launcher.exe"
$oldGame = Join-Path $installPath "game.exe"
$oldAssets = Join-Path $installPath "assets"

$backupLauncher = Join-Path $backup "launcher.exe"
$backupGame = Join-Path $backup "game.exe"
$backupAssets = Join-Path $backup "assets"

try {
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    New-Item -ItemType Directory -Force -Path $backup | Out-Null

    Expand-Archive -LiteralPath $archivePath -DestinationPath $stage -Force

    $newLauncher = Join-Path $stage "launcher.exe"
    $newGame = Join-Path $stage "game.exe"
    $newAssets = Join-Path $stage "assets"

    if (!(Test-Path $newLauncher -PathType Leaf)) {
        throw "launcher.exe is missing from archive"
    }

    if (!(Test-Path $newGame -PathType Leaf)) {
        throw "game.exe is missing from archive"
    }

    if (!(Test-Path $newAssets -PathType Container)) {
        throw "assets folder is missing from archive"
    }

    if (Test-Path $oldLauncher) {
        Move-Item $oldLauncher $backupLauncher
        $launcherBackedUp = $true
    }

    if (Test-Path $oldGame) {
        Move-Item $oldGame $backupGame
        $gameBackedUp = $true
    }

    if (Test-Path $oldAssets) {
        Move-Item $oldAssets $backupAssets
        $assetsBackedUp = $true
    }

    $launcherInstalled = $true
    Copy-Item $newLauncher $oldLauncher

    $gameInstalled = $true
    Copy-Item $newGame $oldGame

    $assetsInstalled = $true
    Copy-Item $newAssets $oldAssets -Recurse
    
    Start-Process -FilePath $oldLauncher -WorkingDirectory $installPath

    Remove-Item $work -Recurse -Force
    Remove-Item $archivePath -Force -ErrorAction SilentlyContinue
}
catch {
    Write-Host "Update failed: $_" -ForegroundColor Red

    if ($launcherInstalled -and (Test-Path $oldLauncher)) {
        Remove-Item $oldLauncher -Force
    }

    if ($gameInstalled -and (Test-Path $oldGame)) {
        Remove-Item $oldGame -Force
    }

    if ($assetsInstalled -and (Test-Path $oldAssets)) {
        Remove-Item $oldAssets -Recurse -Force
    }

    if ($launcherBackedUp -and (Test-Path $backupLauncher)) {
        Move-Item $backupLauncher $oldLauncher
    }

    if ($gameBackedUp -and (Test-Path $backupGame)) {
        Move-Item $backupGame $oldGame
    }

    if ($assetsBackedUp -and (Test-Path $backupAssets)) {
        Move-Item $backupAssets $oldAssets
    }

    Write-Host "Rollback completed." -ForegroundColor Green
    Read-Host "Press Enter to close"
}
"#;

    let _script_path =
        std::env::temp_dir().join(format!("industrialize-install-{}.ps1", std::process::id()));

    std::fs::write(&_script_path, _script).map_err(|_error| _error.to_string())?;

    ProcessCommand::new("powershell.exe")
        .arg("-NoProfile")
        .arg("-ExecutionPolicy")
        .arg("Bypass")
        .arg("-File")
        .arg(&_script_path)
        .arg(_archive)
        .arg(&_directory)
        .arg(std::process::id().to_string())
        .spawn()
        .map_err(|_error| _error.to_string())?;

    Ok(())
}
