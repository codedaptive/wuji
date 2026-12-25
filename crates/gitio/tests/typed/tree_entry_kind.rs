// codechi:test zit
use wuji_api::GitObjects;
use crate::fixture::{commit, repo, special_tree};
use std::{panic::catch_unwind, path::Path};
use wuji_types::TreeEntryKind;

#[test]
fn tree_entry_kind_reports_each_kind_and_absence() {
    let cases = [
        ("file", Some(TreeEntryKind::File)),
        ("exec", Some(TreeEntryKind::ExecutableFile)),
        ("link", Some(TreeEntryKind::Link)),
        ("sub", Some(TreeEntryKind::NestedRepository)),
        ("dir", Some(TreeEntryKind::Folder)),
        ("absent", None),
    ];
    let mut failed = Vec::new();
    for (path, expected) in cases {
        for input in ["tree", "commit"] {
            let name = format!("{input}: {path}");
            let result = catch_unwind(|| {
                let r = repo();
                let tree = special_tree(&r.git);
                let base = if input == "commit" { commit(&r.git, &tree, &[], "base\n") } else { tree };
                assert_eq!(r.git.tree_entry_kind(&base, Path::new(path)).unwrap(), expected, "{name}");
            });
            if result.is_err() { failed.push(name); }
            else { eprintln!("PASS row: {name}"); }
        }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
