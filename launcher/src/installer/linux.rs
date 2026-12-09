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
install="$2"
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

rollback() {
    result=$?

    if [ "$result" -ne 0 ]; then
        [ "$launcher_installed" -eq 1 ] && rm -f "$install/launcher"
        [ "$game_installed" -eq 1 ] && rm -f "$install/game"
        [ "$assets_installed" -eq 1 ] && rm -rf "$install/assets"

        [ -e "$backup/launcher" ] && mv "$backup/launcher" "$install/launcher"
        [ -e "$backup/game" ] && mv "$backup/game" "$install/game"
        [ -e "$backup/assets" ] && mv "$backup/assets" "$install/assets"

        echo "Update failed. Rollback completed."
        read -r -p "Press Enter to close..."
    fi
}

trap rollback EXIT

tar -xzf "$archive" -C "$stage"

test -f "$stage/launcher" || { echo "launcher is missing"; exit 1; }
test -f "$stage/game" || { echo "game is missing"; exit 1; }
test -d "$stage/assets" || { echo "assets folder is missing"; exit 1; }

if [ -e "$install/launcher" ]; then
    mv "$install/launcher" "$backup/launcher"
fi

if [ -e "$install/game" ]; then
    mv "$install/game" "$backup/game"
fi

if [ -e "$install/assets" ]; then
    mv "$install/assets" "$backup/assets"
fi

launcher_installed=1
install -m 755 "$stage/launcher" "$install/launcher"

game_installed=1
install -m 755 "$stage/game" "$install/game"

assets_installed=1
cp -a "$stage/assets" "$install/assets"

"$install/launcher" &
rm -f "$archive"
trap - EXIT
rm -rf "$work"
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
