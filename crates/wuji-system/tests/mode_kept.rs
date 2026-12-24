// codechi:test zit
mod support;

use wuji_api::{contract::FileSystemOwner, FileSystem};
use wuji_types::BuildDirClone;

#[cfg(unix)]
#[test]
fn append_line_preserves_executable_mode() {
    for (name, executable, expected) in [("existing", true, true), ("new", false, false)] {
        let owner = support::Owner::fresh();
        let path = owner.root.join("log");
        if executable {
            owner.system.write_whole_executable(&path, b"first\n").unwrap();
        }
        owner.system.append_line(&path, b"second").unwrap();
        assert_eq!(owner.system.runnable(&path), expected, "{name}");
    }
}

#[test]
fn rename_preserves_executable_mode() {
    let owner = support::Owner::fresh();
    let from = owner.root.join("from");
    let to = owner.root.join("to");
    owner.system.write_whole_executable(&from, b"file").unwrap();
    owner.system.rename(&from, &to).unwrap();
    assert!(owner.system.runnable(&to));
}

#[test]
fn clone_tree_preserves_executable_mode() {
    let owner = support::Owner::fresh();
    if !owner.clones() {
        return;
    }
    let parent = owner.root.join("parent");
    let folder = owner.root.join("folder");
    std::fs::create_dir(&folder).unwrap();
    owner.system.write_whole_executable(&parent.join("target/app"), b"file").unwrap();
    let result = owner.system.clone_tree(&parent, &folder, "target");
    assert!(matches!(result, BuildDirClone::Shared { .. } | BuildDirClone::Copied { .. }), "{result:?}");
    assert!(owner.system.runnable(&folder.join("target/app")));
}
