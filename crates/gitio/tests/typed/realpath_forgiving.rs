// codechi:test zit
use crate::fixture::repo;
use std::fs;
use std::path::Path;

/// For each row (a path under `root` as given, the answer relative to `root`), realpath_forgiving's answer is the
/// literal join from `root`, as text with a forward slash for each backslash on Windows.
fn assert_rows(root: &Path, rows: &[(&str, &str)]) {
    for (given, want) in rows {
        let text = root.join(want).to_str().unwrap().to_owned();
        let expected = if cfg!(windows) { text.replace('\\', "/") } else { text };
        let answer = gitio::realpath_forgiving(&root.join(given));
        assert_eq!(answer.to_str(), Some(expected.as_str()), "{given}");
    }
}

/// Each row: a path under the repository with no symlink in it, and its answer.
#[test]
fn realpath_forgiving_resolves_the_existing_prefix_and_keeps_the_rest() {
    let r = repo();
    fs::create_dir_all(r.path.join("real/sub")).unwrap();
    let rows = [
        ("real/sub/../sub", "real/sub"),
        ("real/gone/tail", "real/gone/tail"),
        ("real/sub/../gone", "real/gone"),
    ];
    assert_rows(&r.path, &rows);
}

/// Each row: a path through `link`, a symlink to `real`, and its answer.
#[cfg(unix)]
#[test]
fn realpath_forgiving_resolves_a_symlink_in_the_existing_prefix() {
    let r = repo();
    fs::create_dir_all(r.path.join("real/sub")).unwrap();
    std::os::unix::fs::symlink(r.path.join("real"), r.path.join("link")).unwrap();
    let rows = [
        ("link/gone/tail", "real/gone/tail"),
        ("link/sub", "real/sub"),
        ("link/sub/../gone", "real/gone"),
    ];
    assert_rows(&r.path, &rows);
}
