// codechi:test zit
use crate::fixture::{commit, repo, set_ref, tree};
use gitio::Git;
use std::{fs, panic::catch_unwind};

#[test]
fn folder_named_in_error() {
    let cases = [
        "status_paths", "set_index", "list_refs in own repo",
        "status_paths outside repo", "status_paths missing folder", "set_index missing folder",
    ];
    let mut failed = Vec::new();
    for name in cases {
        let result = catch_unwind(|| {
            let r = repo();
            let contents = tree(&r.git, &[("file", b"contents\n")]);
            let first = commit(&r.git, &contents, &[], "first\n");
            set_ref(&r.git, "refs/heads/main", &first);
            if name == "status_paths outside repo" || name.ends_with("missing folder") {
                let outside = repo();
                fs::rename(outside.path.join(".git"), outside.path.join("saved-git-dir")).unwrap();
                let folder = outside.path.join(if name == "status_paths outside repo" { "plain" } else { "missing" });
                if name == "status_paths outside repo" { fs::create_dir(&folder).unwrap(); }
                let error = match name {
                    "status_paths outside repo" | "status_paths missing folder" => r.git.status_paths(&folder).map(|_| ()),
                    "set_index missing folder" => r.git.set_index(&folder, &contents),
                    _ => unreachable!(),
                }.unwrap_err();
                if name == "status_paths outside repo" {
                    assert_eq!(error.code, Some(128), "{name}: {error:?}");
                    assert_eq!(error.args, vec!["-C", folder.to_string_lossy().as_ref()], "{name}");
                    assert_eq!(error.stderr, "fatal: not a git repository", "{name}");
                } else {
                    assert_eq!(error.code, None, "{name}: {error:?}");
                    assert!(error.args.is_empty(), "{name}: {error:?}");
                    assert_eq!(error.stderr, format!("no folder at {}", folder.to_string_lossy()), "{name}");
                    assert!(!error.is_unavailable(), "{name}: {error:?}");
                }
                return;
            }
            let broken = r.path.join("broken");
            fs::create_dir(&broken).unwrap();
            fs::write(broken.join(".git"), format!("gitdir: {}\n", r.path.join("missing-gitdir").display())).unwrap();
            let folder = r.path.join("broken/../broken");
            let error = match name {
                "status_paths" => r.git.status_paths(&folder).map(|_| ()),
                "set_index" => r.git.set_index(&folder, &contents),
                "list_refs in own repo" => Git::new(&folder).list_refs("").map(|_| ()),
                _ => unreachable!(),
            }.unwrap_err();
            assert_eq!(error.code, Some(128), "{name}: {error:?}");
            assert!(!error.args.is_empty(), "{name}: {error:?}");
            if name == "list_refs in own repo" {
                assert_ne!(error.args[0], "-C", "{name}: {error:?}");
            } else {
                assert!(error.args.len() > 2, "{name}: {error:?}");
                assert_eq!(&error.args[..2], &["-C", folder.to_string_lossy().as_ref()], "{name}");
            }
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
