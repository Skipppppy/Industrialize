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

$work = Join-Path $env:TEMP ("industrialize-update-" + [guid]::NewGuid().ToString("N"))
$stage = Join-Path $work "stage"
$backup = Join-Path $work "backup"

$launcherInstalled = $false
$gameInstalled = $false
$assetsInstalled = $false

$launcherBackedUp = $false
$gameBackedUp = $false
$assetsBackedUp = $false

$completed = $false

$oldLauncher = Join-Path $installPath "launcher.exe"
$oldGame = Join-Path $installPath "game.exe"
$oldAssets = Join-Path $installPath "assets"

$backupLauncher = Join-Path $backup "launcher.exe"
$backupGame = Join-Path $backup "game.exe"
$backupAssets = Join-Path $backup "assets"

$newLauncherTemp = Join-Path $installPath ".launcher.exe.new"
$newGameTemp = Join-Path $installPath ".game.exe.new"
$newAssetsTemp = Join-Path $installPath ".assets.new"

try {
    Wait-Process -Id $parentPid -ErrorAction SilentlyContinue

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
        Move-Item -LiteralPath $oldLauncher -Destination $backupLauncher
        $launcherBackedUp = $true
    }

    if (Test-Path $oldGame) {
        Move-Item -LiteralPath $oldGame -Destination $backupGame
        $gameBackedUp = $true
    }

    if (Test-Path $oldAssets) {
        Move-Item -LiteralPath $oldAssets -Destination $backupAssets
        $assetsBackedUp = $true
    }

    Copy-Item -LiteralPath $newLauncher -Destination $newLauncherTemp
    Move-Item -LiteralPath $newLauncherTemp -Destination $oldLauncher
    $launcherInstalled = $true

    Copy-Item -LiteralPath $newGame -Destination $newGameTemp
    Move-Item -LiteralPath $newGameTemp -Destination $oldGame
    $gameInstalled = $true

    Copy-Item -LiteralPath $newAssets -Destination $newAssetsTemp -Recurse
    Move-Item -LiteralPath $newAssetsTemp -Destination $oldAssets
    $assetsInstalled = $true

    Start-Process -FilePath $oldLauncher -WorkingDirectory $installPath

    $completed = $true
}
catch {
    Write-Host "Update failed: $_" -ForegroundColor Red

    Remove-Item -LiteralPath $newLauncherTemp -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $newGameTemp -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $newAssetsTemp -Recurse -Force -ErrorAction SilentlyContinue

    if ($launcherInstalled) {
        Remove-Item -LiteralPath $oldLauncher -Force -ErrorAction SilentlyContinue
    }

    if ($gameInstalled) {
        Remove-Item -LiteralPath $oldGame -Force -ErrorAction SilentlyContinue
    }

    if ($assetsInstalled) {
        Remove-Item -LiteralPath $oldAssets -Recurse -Force -ErrorAction SilentlyContinue
    }

    if ($launcherBackedUp -and (Test-Path $backupLauncher)) {
        Move-Item -LiteralPath $backupLauncher -Destination $oldLauncher
    }

    if ($gameBackedUp -and (Test-Path $backupGame)) {
        Move-Item -LiteralPath $backupGame -Destination $oldGame
    }

    if ($assetsBackedUp -and (Test-Path $backupAssets)) {
        Move-Item -LiteralPath $backupAssets -Destination $oldAssets
    }

    Write-Host "Rollback completed." -ForegroundColor Yellow
    Read-Host "Press Enter to close"
}
finally {
    if ($completed) {
        Remove-Item -LiteralPath $archivePath -Force -ErrorAction SilentlyContinue
    }

    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue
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
