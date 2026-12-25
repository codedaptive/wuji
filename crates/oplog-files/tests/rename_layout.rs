// codechi:test zit
mod support;
use support::Owner;
use oplog_files::{move_store_folder as move_folder, old_folder_left as left, Files, FolderMoved};
use std::fs;
use wuji_types::RenameError;

const PAIRS: [(&str, &str, &str); 3] = [
    ("mortar-folder.json", "wuji-folder.json", "folder"),
    ("mortar-join.json", "wuji-join.json", "join"),
    ("mortar-commit-files-pending", "wuji-commit-files-pending", "pending"),
];

fn legacy() -> Owner {
    let owner = Owner::fresh();
    let store = owner.common.join("mortar");
    fs::create_dir_all(store.join("locks")).unwrap();
    fs::write(store.join("oplog.jsonl"), b"old\n").unwrap();
    fs::write(store.join("guard.json"), b"old guard").unwrap();
    let worktree = owner.common.join("worktrees/a");
    fs::create_dir_all(&worktree).unwrap();
    for dir in [&owner.common, &worktree] {
        for (old, _, value) in PAIRS {
            fs::write(dir.join(old), value).unwrap();
        }
    }
    owner
}

#[test]
fn legacy_layout_moves_and_remains_usable() {
    let owner = legacy();
    let common = &owner.common;
    let moved = move_folder(common).unwrap();
    assert!(moved.folder);
    assert!(moved.left_old.is_empty());
    assert!(!common.join("mortar").exists());
    assert!(common.join("wuji/locks").is_dir());
    assert_eq!(fs::read(common.join("wuji/guard.json")).unwrap(), b"old guard");
    let mut expected = Vec::new();
    for dir in [common, &common.join("worktrees/a")] {
        for (old, new, value) in PAIRS {
            assert!(!dir.join(old).exists());
            assert_eq!(fs::read_to_string(dir.join(new)).unwrap(), value);
            expected.push(dir.join(new));
        }
    }
    assert_eq!(moved.files, expected);
    owner.files.store().log.append(b"next").unwrap();
    assert_eq!(move_folder(common).unwrap(), FolderMoved::default());
    assert_eq!(fs::read(common.join("wuji/oplog.jsonl")).unwrap(), b"old\nnext\n");
}

#[test]
fn both_folders_refuse_without_changing_layout() {
    let owner = legacy();
    let common = &owner.common;
    fs::create_dir(common.join("wuji")).unwrap();
    fs::write(common.join("wuji/guard.json"), b"new guard").unwrap();
    assert!(matches!(move_folder(common), Err(RenameError::BothFolders { old, new })
        if old == common.join("mortar") && new == common.join("wuji")));
    assert_eq!(fs::read(common.join("mortar/guard.json")).unwrap(), b"old guard");
    assert_eq!(fs::read(common.join("wuji/guard.json")).unwrap(), b"new guard");
    for dir in [common, &common.join("worktrees/a")] {
        for (old, new, value) in PAIRS {
            assert_eq!(fs::read_to_string(dir.join(old)).unwrap(), value);
            assert!(!dir.join(new).exists());
        }
    }
}

#[test]
fn files_with_new_names_leave_old_and_report_them() {
    let owner = legacy();
    let common = &owner.common;
    let worktree = common.join("worktrees/a");
    fs::write(common.join("wuji-folder.json"), b"new folder").unwrap();
    fs::write(worktree.join("wuji-join.json"), b"new join").unwrap();
    let moved = move_folder(common).unwrap();
    assert_eq!(moved.left_old, [common.join("mortar-folder.json"), worktree.join("mortar-join.json")]);
    assert_eq!(fs::read(common.join("mortar-folder.json")).unwrap(), b"folder");
    assert_eq!(fs::read(common.join("wuji-folder.json")).unwrap(), b"new folder");
    assert_eq!(fs::read(worktree.join("mortar-join.json")).unwrap(), b"join");
    assert_eq!(fs::read(worktree.join("wuji-join.json")).unwrap(), b"new join");
}

#[test]
fn move_store_folder() {
    let owner = Owner::fresh();
    assert_eq!(move_folder(&owner.common).unwrap(), FolderMoved::default());
    assert_eq!(fs::read_dir(&owner.common).unwrap().count(), 0);
}

#[test]
fn old_folder_left() {
    let owner = Owner::fresh();
    let common = &owner.common;
    let old = common.join("mortar");
    assert_eq!(left(common), None);
    assert_eq!(Files::at(common).store().old_folder_left, None);
    fs::create_dir(&old).unwrap();
    assert_eq!(left(common), Some(old.clone()));
    assert_eq!(Files::at(common).store().old_folder_left, Some(old.as_path()));
    assert_eq!(Files::of_lock(&common.join("wuji/locks/land.lock")).store().old_folder_left, None);
    fs::create_dir(common.join("wuji")).unwrap();
    assert_eq!(left(common), None);
    assert_eq!(Files::at(common).store().old_folder_left, None);
    fs::remove_dir(old).unwrap();
    assert_eq!(left(common), None);
    assert_eq!(Files::at(common).store().old_folder_left, None);
}
