// codechi:test zut
use crate::admin_dir_of::admin_dir_of;
use std::path::{Path, PathBuf};

#[test]
fn names_the_admin_folder_whose_gitdir_is_the_root() {
    let abs = |p: &str| if cfg!(windows) { format!("C:{p}") } else { p.to_string() };
    let dirs = |entries: &[(&str, &str)]| -> Vec<(PathBuf, String)> {
        entries.iter().map(|(dir, gitdir)| (PathBuf::from(abs(dir)), abs(gitdir))).collect()
    };
    let resolve = |path: &Path| {
        let text = path.to_str().map(|t| t.replace('\\', "/"));
        if text == Some(abs("/r/.git/worktrees/rel/../../../rel/.git")) {
            PathBuf::from(abs("/private/r/rel/.git"))
        } else {
            PathBuf::from(abs("/unresolved"))
        }
    };
    let rel = || vec![(PathBuf::from(abs("/r/.git/worktrees/rel")), "../../../rel/.git\n".to_string())];
    let cases = [
        ("absolute", "/w/a", dirs(&[("/r/.git/worktrees/a", "/w/a/.git")]), Some("/r/.git/worktrees/a")),
        ("trailing newline", "/w/a", dirs(&[("/r/.git/worktrees/a", "/w/a/.git\n")]), Some("/r/.git/worktrees/a")),
        ("trailing space", "/w/a", dirs(&[("/r/.git/worktrees/a", "/w/a/.git ")]), Some("/r/.git/worktrees/a")),
        ("trailing tab", "/w/a", dirs(&[("/r/.git/worktrees/a", "/w/a/.git\t")]), Some("/r/.git/worktrees/a")),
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
        let expected = expected.map(|dir| PathBuf::from(abs(dir)));
        assert_eq!(admin_dir_of(Path::new(&abs(root)), &admin_dirs, resolve), expected, "{name}");
    }
    let rooted = vec![(PathBuf::from(abs("/r/.git/worktrees/a")), "/w/a/.git".to_string())];
    assert_eq!(
        admin_dir_of(Path::new("/w/a"), &rooted, resolve),
        Some(PathBuf::from(abs("/r/.git/worktrees/a"))),
        "rooted, no drive"
    );
}
