// codechi:test rit
use wuji_api::{GitFolder, GitRepo};
use crate::fixture::{repo, special_tree};
use crate::support::raw_opts;
use std::{fs, panic::catch_unwind, path::PathBuf};
use testkit::raw_git;
use wuji_types::{NestedPin, Oid};

#[test]
fn nested_pins_lists_index_pins_from_any_folder_without_writing() {
    let cases = [("top", "", true), ("subfolder", "dir", true), ("empty", "", false)];
    let mut failed = Vec::new();
    for (name, folder, has_pins) in cases {
        let result = catch_unwind(|| {
            let r = repo();
            let expected = if has_pins {
                special_tree(&r.git);
                let id = raw_git(&r.git.repo(), &["rev-parse", ":sub"], &raw_opts());
                let id = Oid::parse(String::from_utf8(id.stdout).unwrap().trim()).unwrap();
                raw_git(&r.git.repo(), &["update-index", "--add", "--cacheinfo", "160000", id.as_str(), "dir/inner"], &raw_opts());
                fs::create_dir_all(r.git.repo().join("dir")).unwrap();
                vec![
                    NestedPin { path: PathBuf::from("dir/inner"), commit: id.clone() },
                    NestedPin { path: PathBuf::from("sub"), commit: id },
                ]
            } else { vec![] };
            let index = r.git.repo().join(".git/index");
            let before = fs::read(&index).ok();
            assert_eq!(r.git.nested_pins(&r.git.repo().join(folder)).unwrap(), expected, "{name}");
            assert_eq!(fs::read(&index).ok(), before, "{name}: index changed");
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
