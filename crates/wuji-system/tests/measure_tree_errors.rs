// codechi:test zit
mod support;

use std::{fs, io::ErrorKind};
use wuji_api::{contract::FileSystemOwner, FileSystem};

#[test]
fn measure_tree_names_an_unreadable_root() {
    let owner = support::Owner::fresh();
    let tree = owner.root.join("tree");
    fs::create_dir(&tree).unwrap();
    fs::write(tree.join("a.txt"), "content").unwrap();
    if !owner.make_unreadable(&tree) {
        eprintln!("measure_tree_names_an_unreadable_root: skipped, this owner cannot make a folder unreadable here");
        return;
    }

    let error = owner.system.measure_tree(&tree, &[]).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    let text = error.to_string();
    assert!(text.starts_with(&format!("{}: ", tree.display())), "unexpected error: {text}");
}
