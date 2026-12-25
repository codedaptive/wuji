// codechi:test rit
use wuji_api::GitFolder;
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{fs, panic::catch_unwind, path::PathBuf};
use testkit::{raw_git, RawGitOpts};
use wuji_types::{FolderMoveOutcome, Oid};

#[test]
fn folder_move_identical_untracked() {
    #[derive(Clone, Copy)]
    enum Setup {
        Untracked, StagedOther, Stage(&'static [&'static str]),
        StageThenEdit(&'static str, &'static [u8]),
        IndexStep(&'static [(&'static str, &'static [u8])]),
    }
    struct Case {
        name: &'static str,
        folder: &'static str,
        old: &'static [(&'static str, &'static [u8])],
        new: &'static [(&'static str, &'static [u8])],
        files: &'static [(&'static str, &'static [u8], u32)],
        executable: bool,
        setup: Setup,
        outcome: FolderMoveOutcome,
        expected_index: Option<&'static [(&'static str, &'static [u8])]>,
    }
    let mut cases = vec![
        Case {
            folder: "", name: "all identical", old: &[],
            new: &[("a", b"alpha\n"), ("b", b"beta\n")],
            files: &[("a", b"alpha\n", 0o644), ("b", b"beta\n", 0o644)],
            executable: false, setup: Setup::Untracked, outcome: FolderMoveOutcome::Moved, expected_index: None,
        },
        Case {
            folder: "", name: "mixed", old: &[],
            new: &[("a", b"alpha\n"), ("b", b"beta\n")],
            files: &[("a", b"alpha\n", 0o644), ("b", b"other\n", 0o644)],
            executable: false, setup: Setup::Untracked,
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("b")]), expected_index: None,
        },
    ];
    #[cfg(unix)]
    cases.extend([
        Case {
            folder: "", name: "same bytes other mode", old: &[], new: &[("run", b"run\n")],
            files: &[("run", b"run\n", 0o644)], executable: true, setup: Setup::Untracked,
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("run")]), expected_index: None,
        },
        Case {
            folder: "", name: "executable match", old: &[], new: &[("run", b"run\n")],
            files: &[("run", b"run\n", 0o755)], executable: true, setup: Setup::Untracked,
            outcome: FolderMoveOutcome::Moved, expected_index: None,
        },
    ]);
    cases.extend([
        Case {
            folder: "", name: "staged as added", old: &[], new: &[("a", b"alpha\n")],
            files: &[("a", b"alpha\n", 0o644)], executable: false, setup: Setup::StagedOther,
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("a")]),
            expected_index: Some(&[("a", b"staged\n")]),
        },
        Case {
            folder: "", name: "repeat after index step", old: &[], new: &[("a", b"alpha\n")],
            files: &[("a", b"alpha\n", 0o644)], executable: false, setup: Setup::IndexStep(&[("a", b"alpha\n")]),
            outcome: FolderMoveOutcome::Moved, expected_index: None,
        },
        Case {
            folder: "", name: "staged as added equal to new", old: &[], new: &[("a", b"alpha\n")],
            files: &[("a", b"alpha\n", 0o644)], executable: false, setup: Setup::Stage(&["a"]),
            outcome: FolderMoveOutcome::Moved, expected_index: None,
        },
        Case {
            folder: "", name: "staged change on a path the move rewrites",
            old: &[("m", b"old\n")], new: &[("m", b"new\n")],
            files: &[("m", b"mine\n", 0o644)], executable: false, setup: Setup::Stage(&["m"]),
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("m")]),
            expected_index: Some(&[("m", b"mine\n")]),
        },
        Case {
            folder: "", name: "second refusal after take-in",
            old: &[("m", b"old\n"), ("s", b"s\n")],
            new: &[("a", b"alpha\n"), ("m", b"new\n"), ("s", b"s\n")],
            files: &[("a", b"alpha\n", 0o644), ("m", b"mine\n", 0o644), ("s", b"s2\n", 0o644)],
            executable: false, setup: Setup::Stage(&["s"]),
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("m")]),
            expected_index: Some(&[("m", b"old\n"), ("s", b"s2\n")]),
        },
        Case {
            folder: "", name: "two identical, one in a subfolder", old: &[],
            new: &[("a", b"alpha\n"), ("sub/b", b"beta\n")],
            files: &[("a", b"alpha\n", 0o644), ("sub/b", b"beta\n", 0o644)],
            executable: false, setup: Setup::Untracked, outcome: FolderMoveOutcome::Moved, expected_index: None,
        },
        Case {
            folder: "sub", name: "folder given as a subfolder",
            old: &[("sub/k", b"k\n")],
            new: &[("sub/k", b"k\n"), ("a", b"alpha\n"), ("sub/b", b"beta\n")],
            files: &[("sub/k", b"k\n", 0o644), ("a", b"alpha\n", 0o644), ("sub/b", b"beta\n", 0o644)],
            executable: false, setup: Setup::Untracked, outcome: FolderMoveOutcome::Moved, expected_index: None,
        },
        Case {
            folder: "", name: "staged equal to new beside a blocker",
            old: &[("m", b"old\n")], new: &[("m", b"new\n"), ("x", b"alpha\n")],
            files: &[("m", b"mine\n", 0o644), ("x", b"alpha\n", 0o644)],
            executable: false, setup: Setup::Stage(&["x"]),
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("m")]),
            expected_index: Some(&[("m", b"old\n"), ("x", b"alpha\n")]),
        },
        Case {
            folder: "", name: "repeat after index step beside a blocker",
            old: &[("m", b"old\n")], new: &[("a", b"alpha\n"), ("m", b"new\n")],
            files: &[("a", b"alpha\n", 0o644), ("m", b"mine\n", 0o644)],
            executable: false, setup: Setup::IndexStep(&[("a", b"alpha\n"), ("m", b"old\n")]),
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("m")]),
            expected_index: Some(&[("a", b"alpha\n"), ("m", b"old\n")]),
        },
        Case {
            folder: "", name: "tracked, staged deletion, file holds new bytes",
            old: &[("m", b"old\n")], new: &[("m", b"new\n")],
            files: &[("m", b"new\n", 0o644)], executable: false, setup: Setup::IndexStep(&[]),
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("m")]), expected_index: Some(&[]),
        },
        Case {
            folder: "", name: "tracked, staged at new, edited, beside an untracked file that differs",
            old: &[("m", b"old\n")], new: &[("m", b"new\n"), ("x", b"x-new\n")],
            files: &[("m", b"mine\n", 0o644), ("x", b"other\n", 0o644)],
            executable: false, setup: Setup::IndexStep(&[("m", b"new\n")]),
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("x")]),
            expected_index: Some(&[("m", b"new\n")]),
        },
        Case {
            folder: "", name: "staged equal to new beside an identical untracked file and a blocker",
            old: &[("m", b"old\n")], new: &[("a", b"alpha\n"), ("m", b"new\n"), ("x", b"alpha\n")],
            files: &[("a", b"alpha\n", 0o644), ("m", b"mine\n", 0o644), ("x", b"alpha\n", 0o644)],
            executable: false, setup: Setup::Stage(&["x"]),
            outcome: FolderMoveOutcome::Refused(vec![PathBuf::from("m")]),
            expected_index: Some(&[("m", b"old\n"), ("x", b"alpha\n")]),
        },
        Case {
            folder: "", name: "staged as added equal to new, local edit on top",
            old: &[], new: &[("x", b"alpha\n")], files: &[("x", b"edited\n", 0o644)],
            executable: false, setup: Setup::StageThenEdit("x", b"alpha\n"),
            outcome: FolderMoveOutcome::Moved, expected_index: None,
        },
        Case {
            folder: "", name: "staged change to an untouched path survives",
            old: &[("s", b"s\n")], new: &[("a", b"alpha\n"), ("s", b"s\n")],
            files: &[("a", b"alpha\n", 0o644), ("s", b"s2\n", 0o644)],
            executable: false, setup: Setup::Stage(&["s"]), outcome: FolderMoveOutcome::Moved,
            expected_index: Some(&[("a", b"alpha\n"), ("s", b"s2\n")]),
        },
    ]);
    let mut failed = Vec::new();
    for case in cases {
        let name = case.name;
        let result = catch_unwind(|| {
            let r = repo();
            let mut old_files = vec![("keep", b"base\n".as_slice())];
            old_files.extend_from_slice(case.old);
            let old_tree = tree(&r.git, &old_files);
            let mut new_files = vec![("keep", b"base\n".as_slice())];
            new_files.extend_from_slice(case.new);
            let mut new_tree = tree(&r.git, &new_files);
            if case.executable {
                let mut opts = raw_opts();
                opts.env.push(("GIT_INDEX_FILE".into(), r.path.join(".git/executable-fixture-index").into_os_string()));
                raw_git(&r.path, &["read-tree", new_tree.as_str()], &opts);
                let blob = raw_git(&r.path, &["hash-object", "-w", "--stdin"], &RawGitOpts {
                    stdin: Some(b"run\n".to_vec()), ..raw_opts()
                });
                let blob = std::str::from_utf8(&blob.stdout).unwrap().trim();
                raw_git(&r.path, &["update-index", "--cacheinfo", "100755", blob, "run"], &opts);
                let written = raw_git(&r.path, &["write-tree"], &opts);
                new_tree = Oid::parse(std::str::from_utf8(&written.stdout).unwrap().trim()).unwrap();
            }
            let old_commit = commit(&r.git, &old_tree, &[], "old\n");
            set_ref(&r.git, "refs/heads/main", &old_commit);
            raw_git(&r.path, &["checkout", "--force", "main"], &raw_opts());
            for (path, bytes, _mode) in case.files {
                let path = r.path.join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, bytes).unwrap();
                #[cfg(unix)]
                fs::set_permissions(&path, fs::Permissions::from_mode(*_mode)).unwrap();
            }
            match case.setup {
                Setup::Untracked => {}
                Setup::StagedOther => {
                    fs::write(r.path.join("a"), b"staged\n").unwrap();
                    raw_git(&r.path, &["add", "a"], &raw_opts());
                    fs::write(r.path.join("a"), b"alpha\n").unwrap();
                }
                Setup::Stage(paths) => {
                    let mut args = vec!["add", "--"];
                    args.extend_from_slice(paths);
                    raw_git(&r.path, &args, &raw_opts());
                }
                Setup::StageThenEdit(path, staged) => {
                    let file = r.path.join(path);
                    let edited = fs::read(&file).unwrap();
                    fs::write(&file, staged).unwrap();
                    raw_git(&r.path, &["add", "--", path], &raw_opts());
                    fs::write(&file, edited).unwrap();
                }
                Setup::IndexStep(entries) => {
                    let mut files = vec![("keep", b"base\n".as_slice())];
                    files.extend_from_slice(entries);
                    let adopted = tree(&r.git, &files);
                    r.git.set_index(&r.path, &adopted).unwrap();
                }
            }
            let expected_index = match case.expected_index {
                Some(entries) => {
                    let mut expected_files = vec![("keep", b"base\n".as_slice())];
                    expected_files.extend_from_slice(entries);
                    tree(&r.git, &expected_files)
                }
                None if matches!(case.outcome, FolderMoveOutcome::Moved) => new_tree.clone(),
                None => old_tree.clone(),
            };
            let answer = r.git.folder_move_with_receipts(&r.path.join(case.folder), &old_tree, &new_tree, &|_| false).unwrap();
            assert_eq!(answer, case.outcome, "{name}");
            let index = raw_git(&r.path, &["write-tree"], &raw_opts());
            assert_eq!(std::str::from_utf8(&index.stdout).unwrap().trim(), expected_index.as_str(), "{name}");
            assert_eq!(fs::read(r.path.join("keep")).unwrap(), b"base\n", "{name}");
            #[cfg(unix)]
            assert_eq!(fs::metadata(r.path.join("keep")).unwrap().permissions().mode() & 0o777, 0o644, "{name}: keep");
            for (path, bytes, _mode) in case.files {
                assert_eq!(fs::read(r.path.join(path)).unwrap(), *bytes, "{name}: {path}");
                #[cfg(unix)]
                assert_eq!(fs::metadata(r.path.join(path)).unwrap().permissions().mode() & 0o777, *_mode, "{name}: {path}");
            }
            let head = raw_git(&r.path, &["rev-parse", "HEAD"], &raw_opts());
            assert_eq!(std::str::from_utf8(&head.stdout).unwrap().trim(), old_commit.as_str(), "{name}");
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
