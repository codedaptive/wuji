// codechi:test zit
use wuji_api::GitFolder;
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use std::fs;
use testkit::raw_git;

#[test]
fn snapshot_tree_excluding_cone() {
    let cases = [
        ("tracked outside on disk", (Some(("outside/b", &b"disk out\n"[..])), true, &[
            ("inside/a", &b"changed in\n"[..]), ("outside/b", &b"base out\n"[..]),
        ][..])),
        ("tracked outside absent", (None, false, &[
            ("inside/a", &b"base in\n"[..]), ("outside/b", &b"base out\n"[..]),
        ][..])),
        ("new outside on disk", (Some(("outside/new", &b"new out\n"[..])), true, &[
            ("inside/a", &b"changed in\n"[..]), ("outside/b", &b"base out\n"[..]),
            ("outside/new", &b"new out\n"[..]),
        ][..])),
    ];
    crate::rows(cases, |(outside, change_inside, expected)| {
        let r = repo();
        let base = tree(&r.git, &[("inside/a", b"base in\n"), ("outside/b", b"base out\n")]);
        let base_commit = commit(&r.git, &base, &[], "base\n");
        set_ref(&r.git, "refs/heads/main", &base_commit);
        raw_git(&r.path, &["checkout", "--force", "main"], &raw_opts());
        raw_git(&r.path, &["sparse-checkout", "set", "--cone", "inside"], &raw_opts());
        assert!(!r.path.join("outside/b").exists());
        if let Some((path, contents)) = outside {
            fs::create_dir_all(r.path.join("outside")).unwrap();
            fs::write(r.path.join(path), contents).unwrap();
        }
        if change_inside {
            fs::write(r.path.join("inside/a"), b"changed in\n").unwrap();
        }
        let expected = tree(&r.git, expected);
        let answer = r.git.snapshot_tree_excluding(&base_commit, &[]).unwrap();
        assert_eq!(answer, expected);
    });
}
