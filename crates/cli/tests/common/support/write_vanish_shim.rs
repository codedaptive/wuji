use std::path::{Path, PathBuf};
use std::process::Command;

pub fn write_vanish_shim(command: &mut Command, root: &Path, main: &Path, target: &Path, remove_with_git: bool, at: u32) -> PathBuf {
    let marker = root.join("vanished-marker");
    let shim = root.join("vanished-git-shim");
    std::fs::create_dir(&shim).unwrap();
    testkit::write_git_path_shim(&shim, br#"
if has_arg --absolute-git-dir "$@" && [ ! -e "$WUJI_VANISHED_MARKER" ]; then
    folder=$(pwd -P)
    next_is_dir=0
    for arg in "$@"; do
        if [ "$next_is_dir" = 1 ]; then
            folder=$(cd "$folder" && cd "$arg" && pwd -P)
            next_is_dir=0
        elif [ "$arg" = -C ]; then
            next_is_dir=1
        fi
    done
    if [ "$folder" = "$WUJI_VANISHED_TARGET" ]; then
        count=0
        if [ -e "$WUJI_VANISHED_COUNTER" ]; then
            count=$(cat "$WUJI_VANISHED_COUNTER")
        fi
        count=$((count + 1))
        printf '%s\n' "$count" > "$WUJI_VANISHED_COUNTER"
        if [ "$count" -eq "${WUJI_VANISHED_AT:-1}" ]; then
            : > "$WUJI_VANISHED_MARKER"
            cd /
            if [ "$WUJI_VANISHED_REMOVE" = git ]; then
                "$real_git" -C "$WUJI_VANISHED_MAIN" worktree remove --force --force "$WUJI_VANISHED_TARGET"
            else
                rm -rf "$WUJI_VANISHED_TARGET"
            fi
        fi
    fi
fi
exec "$real_git" "$@"
"#).unwrap();
    command.env("PATH", testkit::path_with_first(&shim))
        .env("WUJI_VANISHED_TARGET", target)
        .env("WUJI_VANISHED_MARKER", &marker)
        .env("WUJI_VANISHED_COUNTER", root.join("vanished-counter"))
        .env("WUJI_VANISHED_AT", at.to_string())
        .env("WUJI_VANISHED_MAIN", main)
        .env("WUJI_VANISHED_REMOVE", if remove_with_git { "git" } else { "directory" });
    marker
}
