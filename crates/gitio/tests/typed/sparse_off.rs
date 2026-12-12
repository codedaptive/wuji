use crate::fixture::{commit, repo, tree};
use crate::support::raw_opts;
use std::{fs, path::Path};
use testkit::raw_git;

#[test]
fn sparse_off() {
    let mut failures = Vec::new();
    for case in ["sparse", "local_changes", "whole", "no_index", "interrupted"] {
        let result = std::panic::catch_unwind(|| {
            let r = repo();
            let files: &[(&str, &[u8])] = &[
                ("d/file", b"in cone\n"),
                ("d/deleted", b"to delete\n"),
                ("e/file", b"out of cone\n"),
            ];
            let base = commit(&r.git, &tree(&r.git, files), &[], "base\n");
            raw_git(&r.path, &["checkout", "--detach", base.as_str()], &raw_opts());
            let folder = if case == "no_index" {
                let folder = r.path.join("linked");
                r.git.worktree_add(&folder, &base, None).unwrap();
                let admin = raw_git(&folder, &["rev-parse", "--absolute-git-dir"], &raw_opts());
                let admin = String::from_utf8(admin.stdout).unwrap();
                assert!(!Path::new(admin.trim()).join("index").exists());
                folder
            } else {
                r.path.clone()
            };
            if matches!(case, "sparse" | "local_changes" | "interrupted") {
                r.git.sparse_set(&folder, &["d".into()]).unwrap();
                assert!(!folder.join("e/file").exists());
            }
            if case == "local_changes" {
                fs::write(folder.join("d/file"), b"edited\n").unwrap();
                fs::remove_file(folder.join("d/deleted")).unwrap();
                fs::write(folder.join("untracked"), b"untracked\n").unwrap();
            }
            if case == "interrupted" {
                fs::write(folder.join(".git/info/sparse-checkout"), b"/*\n").unwrap();
            }
            let index = if case == "whole" {
                Some(raw_git(&folder, &["ls-files", "-s", "-t"], &raw_opts()).stdout)
            } else {
                None
            };
            r.git.sparse_off(&folder).unwrap();
            assert!(!r.git.is_sparse(&folder).unwrap());
            for (path, contents) in files {
                if case == "local_changes" && *path == "d/deleted" {
                    assert!(!folder.join(path).exists(), "{path}");
                } else {
                    let expected: &[u8] = if case == "local_changes" && *path == "d/file" {
                        b"edited\n"
                    } else {
                        contents
                    };
                    assert_eq!(fs::read(folder.join(path)).unwrap(), expected, "{path}");
                }
            }
            if case == "local_changes" {
                assert_eq!(fs::read(folder.join("untracked")).unwrap(), b"untracked\n");
            }
            if let Some(index) = index {
                assert_eq!(raw_git(&folder, &["ls-files", "-s", "-t"], &raw_opts()).stdout, index);
            }
        });
        if result.is_err() {
            failures.push(case);
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
