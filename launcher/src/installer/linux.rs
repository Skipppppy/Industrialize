use std::path::Path;
use std::process::Command as ProcessCommand;

pub(crate) fn _start_install(_archive: &Path) -> Result<(), String> {
    let _directory = std::env::current_exe()
        .map_err(|_error| _error.to_string())?
        .parent()
        .ok_or("Failed to locate launcher directory")?
        .to_path_buf();

    let _script = r#"#!/bin/sh
set -eu

archive="$1"
install_dir="$2"
parent_pid="$3"

while kill -0 "$parent_pid" 2>/dev/null; do
    sleep 0.2
done

work=$(mktemp -d "${TMPDIR:-/tmp}/industrialize-update.XXXXXX")
stage="$work/stage"
backup="$work/backup"

mkdir -p "$stage" "$backup"

launcher_installed=0
game_installed=0
assets_installed=0

launcher_backed_up=0
game_backed_up=0
assets_backed_up=0

completed=0

finish() {
    result=$?
    trap - EXIT

    if [ "$result" -ne 0 ] && [ "$completed" -eq 0 ]; then
        rm -f "$install_dir/.launcher.new"
        rm -f "$install_dir/.game.new"
        rm -rf "$install_dir/.assets.new"

        if [ "$launcher_installed" -eq 1 ]; then
            rm -f "$install_dir/launcher"
        fi

        if [ "$game_installed" -eq 1 ]; then
            rm -f "$install_dir/game"
        fi

        if [ "$assets_installed" -eq 1 ]; then
            rm -rf "$install_dir/assets"
        fi

        if [ "$launcher_backed_up" -eq 1 ]; then
            mv "$backup/launcher" "$install_dir/launcher"
        fi

        if [ "$game_backed_up" -eq 1 ]; then
            mv "$backup/game" "$install_dir/game"
        fi

        if [ "$assets_backed_up" -eq 1 ]; then
            mv "$backup/assets" "$install_dir/assets"
        fi

        printf '%s\n' "Update failed. Rollback completed."
        printf '%s\n' "Temporary files: $work"
        read -r -p "Press Enter to close..." _
    fi

    if [ "$completed" -eq 1 ]; then
        rm -f "$archive"
    fi

    rm -rf "$work"
    rm -f "$0"
    exit "$result"
}

trap finish EXIT

tar -xzf "$archive" -C "$stage"

test -f "$stage/launcher" || { echo "launcher is missing"; exit 1; }
test -f "$stage/game" || { echo "game is missing"; exit 1; }
test -d "$stage/assets" || { echo "assets folder is missing"; exit 1; }

if [ -e "$install_dir/launcher" ]; then
    mv "$install_dir/launcher" "$backup/launcher"
    launcher_backed_up=1
fi

if [ -e "$install_dir/game" ]; then
    mv "$install_dir/game" "$backup/game"
    game_backed_up=1
fi

if [ -e "$install_dir/assets" ]; then
    mv "$install_dir/assets" "$backup/assets"
    assets_backed_up=1
fi

cp "$stage/launcher" "$install_dir/.launcher.new"
chmod 755 "$install_dir/.launcher.new"
mv "$install_dir/.launcher.new" "$install_dir/launcher"
launcher_installed=1

cp "$stage/game" "$install_dir/.game.new"
chmod 755 "$install_dir/.game.new"
mv "$install_dir/.game.new" "$install_dir/game"
game_installed=1

cp -a "$stage/assets" "$install_dir/.assets.new"
mv "$install_dir/.assets.new" "$install_dir/assets"
assets_installed=1

"$install_dir/launcher" </dev/tty &
completed=1
"#;

    let _script_path =
        std::env::temp_dir().join(format!("industrialize-install-{}.sh", std::process::id()));

    std::fs::write(&_script_path, _script).map_err(|_error| _error.to_string())?;

    ProcessCommand::new("sh")
        .arg(&_script_path)
        .arg(_archive)
        .arg(&_directory)
        .arg(std::process::id().to_string())
        .spawn()
        .map_err(|_error| _error.to_string())?;

    Ok(())
}
