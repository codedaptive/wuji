// codechi:test zut
use crate::admin_dir_of::admin_dir_of;
use std::path::{Path, PathBuf};

#[test]
fn names_the_admin_folder_whose_gitdir_is_the_root() {
    let dirs = |entries: &[(&str, &str)]| -> Vec<(PathBuf, String)> {
        entries.iter().map(|(dir, gitdir)| (PathBuf::from(dir), gitdir.to_string())).collect()
    };
    // Stands in for realpath_forgiving: the one relative gitdir the rows use resolves through a symlinked /r.
    let resolve = |path: &Path| match path.to_str() {
        Some("/r/.git/worktrees/rel/../../../rel/.git") => PathBuf::from("/private/r/rel/.git"),
        _ => PathBuf::from("/unresolved"),
    };
    let rel = || dirs(&[("/r/.git/worktrees/rel", "../../../rel/.git\n")]);
    let cases = [
        ("absolute", "/w/a", dirs(&[("/r/.git/worktrees/a", "/w/a/.git")]), Some("/r/.git/worktrees/a")),
        ("trailing newline", "/w/a", dirs(&[("/r/.git/worktrees/a", "/w/a/.git\n")]), Some("/r/.git/worktrees/a")),
        ("doubled slash", "/w/a", dirs(&[("/r/.git/worktrees/a", "/w//a/.git")]), None),
        ("relative, resolved", "/private/r/rel", rel(), Some("/r/.git/worktrees/rel")),
        ("relative, unresolved text", "/r/rel", rel(), None),
        ("main copy", "/r", dirs(&[("/r/.git/worktrees/a", "/w/a/.git")]), None),
        ("no suffix", "/w", dirs(&[("/r/.git/worktrees/x", "/w/x")]), None),
        (
            "several",
            "/w/b",
            dirs(&[
                ("/r/.git/worktrees/a", "/w/a/.git"),
                ("/r/.git/worktrees/b", "/w/b/.git"),
                ("/r/.git/worktrees/c", "/w/c/.git"),
            ]),
            Some("/r/.git/worktrees/b"),
        ),
    ];
    for (name, root, admin_dirs, expected) in cases {
        assert_eq!(admin_dir_of(Path::new(root), &admin_dirs, resolve), expected.map(PathBuf::from), "{name}");
    }
}
