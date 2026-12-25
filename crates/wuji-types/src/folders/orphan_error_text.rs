use std::path::PathBuf;

pub(crate) fn orphan_error_text(paths: &[PathBuf], no_snapshot: bool) -> String {
    let folders = paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ");
    if no_snapshot {
        return format!(
            "attempt folders {folders} have lost their try branch and have no snapshot, so Wuji holds no copy of \
             them; nothing changed; next step: copy out anything wanted, then remove each folder by hand"
        );
    }
    format!(
        "attempt folders {folders} have lost their try branch; nothing changed; next step: keeping or dropping \
         re-makes each from its snapshot first, so have the harness run the same command again"
    )
}
