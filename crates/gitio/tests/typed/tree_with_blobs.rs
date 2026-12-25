// codechi:test rit
use wuji_api::{GitObjects, GitRepo};
use crate::fixture::{commit, repo, special_tree};
use crate::support::raw_opts;
use std::{fs, panic::catch_unwind, path::Path};
use testkit::{raw_git, RawGitOpts};
use wuji_types::{Oid, TreeEntryKind};

#[test]
fn tree_with_blobs_preserves_kinds_and_other_entries() {
    let cases = ["file", "exec", "both", "absent", "link", "dir", "sub", "duplicate", "no_paths", "absent_blob", "nested"];
    let mut failed = Vec::new();
    for name in cases {
        let result = catch_unwind(|| {
            let r = repo();
            let base = special_tree(&r.git);
            let base_commit = commit(&r.git, &base, &[], "base\n");
            let new = raw_git(&r.git.repo(), &["hash-object", "-w", "--stdin"], &RawGitOpts {
                stdin: Some(b"replacement\n".to_vec()), ..raw_opts()
            });
            let new = Oid::parse(String::from_utf8(new.stdout).unwrap().trim()).unwrap();
            fs::create_dir_all(r.git.repo().join("dir")).unwrap();
            fs::write(r.git.repo().join("file"), b"working file\n").unwrap();
            fs::write(r.git.repo().join("dir/keep"), b"working nested file\n").unwrap();
            let index = r.git.repo().join(".git/index");
            let before = fs::read(&index).unwrap();
            let objects = raw_git(&r.git.repo(), &["count-objects", "-v"], &raw_opts()).stdout;
            let paths: Vec<(&str, Oid)> = match name {
                "file" => vec![("file", new.clone())],
                "exec" => vec![("exec", new.clone())],
                "both" => vec![("file", new.clone()), ("exec", new.clone())],
                "nested" => vec![("dir/keep", new.clone())],
                "absent" | "link" | "dir" | "sub" => vec![(name, new.clone())],
                "duplicate" => vec![("file", new.clone()), ("file", new.clone())],
                "no_paths" => vec![],
                "absent_blob" => vec![("file", Oid::parse(&"1".repeat(40)).unwrap())],
                _ => unreachable!(),
            };
            let blobs: Vec<_> = paths.iter().map(|(path, id)| (path.to_string(), id.clone())).collect();
            let input = if name == "no_paths" { &base_commit } else { &base };
            let answer = r.git.tree_with_blobs(input, &blobs);
            match name {
                "file" | "exec" | "both" | "nested" => {
                    let written = answer.unwrap();
                    for (path, _) in &paths {
                        let kind = if *path == "exec" { TreeEntryKind::ExecutableFile } else { TreeEntryKind::File };
                        assert_eq!(r.git.tree_entry_kind(&written, Path::new(path)).unwrap(), Some(kind), "{name}: {path}");
                        assert_eq!(r.git.tree_entry(&written, Path::new(path)).unwrap(), Some(new.clone()), "{name}: {path}");
                    }
                    let diff = raw_git(&r.git.repo(), &["diff-tree", "--no-commit-id", "--name-only", "-r", base.as_str(), written.as_str()], &raw_opts());
                    let expected = match name { "file" => "file\n", "exec" => "exec\n", "nested" => "dir/keep\n", _ => "exec\nfile\n" };
                    assert_eq!(String::from_utf8(diff.stdout).unwrap(), expected, "{name}: other entries changed");
                }
                "no_paths" => assert_eq!(answer.unwrap(), base, "{name}"),
                "absent_blob" => assert!(matches!(&answer, Err(error) if error.code.is_some() && error.stderr.contains(&"1".repeat(40))), "{name}: {answer:?}"),
                _ => {
                    let path = if name == "duplicate" { "file" } else { name };
                    assert!(matches!(&answer, Err(error) if error.stderr.contains(path)), "{name}: {answer:?}");
                    assert_eq!(raw_git(&r.git.repo(), &["count-objects", "-v"], &raw_opts()).stdout, objects, "{name}: wrote an object");
                }
            }
            assert_eq!(fs::read(&index).unwrap(), before, "{name}: index changed");
            assert_eq!(fs::read(r.git.repo().join("file")).unwrap(), b"working file\n", "{name}");
            assert_eq!(fs::read(r.git.repo().join("dir/keep")).unwrap(), b"working nested file\n", "{name}");
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
