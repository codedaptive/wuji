//! Real teardown, deferred deletion and recovery of set-aside folders.
use super::attempt_support::{worktrees, Attempts};
use super::maintenance_support::{caller, Removal, ACTOR};
use crate::support::write;
use folders::{FolderError, Removed, SetAside};
use std::{fs, path::{Path, PathBuf}};

fn remove_set_aside(m: &Removal) -> Result<(Removed, Vec<SetAside>), FolderError> {
    caller(&m.f.git, &m.f.common, || folders::remove_set_aside(
        &m.f.git, &m.folder, true, &[], None, &|_| false, ACTOR))
}

fn set_aside_files(common: &Path) -> Vec<PathBuf> {
    let dir = common.join("wuji/set-aside");
    if !dir.exists() { return Vec::new(); }
    fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect()
}

fn siblings(folder: &Path) -> Vec<PathBuf> {
    let prefix = format!(".{}.wuji-set-aside.", folder.file_name().unwrap().to_str().unwrap());
    fs::read_dir(folder.parent().unwrap()).unwrap().map(|e| e.unwrap().path())
        .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with(&prefix)).collect()
}

#[test]
fn remove_present_sets_aside_until_finished() {
    let m = Removal::new();
    let start = oplog::read_valued_log(&m.f.common).unwrap().records.len();
    let (removed, aside) = remove_set_aside(&m).unwrap();
    assert_eq!(removed, Removed::Present);
    assert_eq!(aside.len(), 1);
    let a = &aside[0];
    assert!(!m.folder.exists());
    assert_eq!(siblings(&m.folder), vec![a.path.clone()]);
    assert_eq!(fs::read(a.path.join("kit/zone/file")).unwrap(), b"zone\n");
    assert_eq!(set_aside_files(&m.f.common), vec![a.file.clone()]);
    let name = a.file.file_name().unwrap().to_str().unwrap();
    assert_eq!(a.path, m.folder.parent().unwrap().join(format!(".removable.wuji-set-aside.{name}")));
    let records = oplog::read_valued_log(&m.f.common).unwrap().records;
    let intent = records[start..].iter().find(|r| r.record.kind == "folder-remove" && r.record.phase == oplog::OpPhase::Intent).unwrap();
    assert!(intent.values.contains(&("folder.1.set_aside".into(), a.path.display().to_string())));
    assert_eq!(fs::read_to_string(&a.file).unwrap(), format!("op_id {}\nkey {}\nfolder {}\nset_aside {}\n", intent.record.op_id, intent.record.key, m.folder.display(), a.path.display()));
    assert!(!m.f.git.worktree_list().unwrap().iter().any(|w| w.path == m.folder || w.path == a.path));
    assert!(folders::finish_set_aside(&aside).is_empty());
    assert!(!a.path.exists());
    assert!(!a.file.exists());
    assert!(set_aside_files(&m.f.common).is_empty());
}

#[test]
fn remove_refuses_untracked_file_without_moving_folder() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/untracked", b"unsaved\n");
    let before_worktrees = worktrees(&m.f.git);
    assert_eq!(fs::read(m.git_dir.join("locked")).unwrap(), b"ccwuji folder\n");
    let FolderError::MoveRefused { path, paths } = remove_set_aside(&m).unwrap_err() else { panic!("expected MoveRefused") };
    assert_eq!(path, m.folder);
    assert_eq!(paths, vec![PathBuf::from("kit/zone/untracked")]);
    assert_eq!(fs::read(m.folder.join("kit/zone/untracked")).unwrap(), b"unsaved\n");
    assert_eq!(fs::read(m.folder.join("kit/zone/file")).unwrap(), b"zone\n");
    assert_eq!(worktrees(&m.f.git), before_worktrees);
    assert_eq!(fs::read(m.git_dir.join("locked")).unwrap(), b"ccwuji folder\n");
    assert!(siblings(&m.folder).is_empty());
    assert!(set_aside_files(&m.f.common).is_empty());
}

#[test]
fn remove_with_modules_runs_gits_remove_in_place_which_refuses() {
    let m = Removal::new();
    fs::create_dir(m.git_dir.join("modules")).unwrap();
    let before_worktrees = worktrees(&m.f.git);
    let FolderError::Git(error) = remove_set_aside(&m).unwrap_err() else { panic!("expected git refusal") };
    assert!(error.stderr.contains("submodules"), "{error:?}");
    assert!(m.folder.is_dir());
    assert_eq!(fs::read(m.folder.join("kit/zone/file")).unwrap(), b"zone\n");
    assert_eq!(worktrees(&m.f.git), before_worktrees);
    assert_eq!(fs::read(m.git_dir.join("locked")).unwrap(), b"ccwuji folder\n");
    assert!(siblings(&m.folder).is_empty());
    assert!(set_aside_files(&m.f.common).is_empty());
}

#[test]
fn sweep_finishes_an_interrupted_deletion() {
    let m = Removal::new();
    let (_, aside) = remove_set_aside(&m).unwrap();
    assert_eq!(aside.len(), 1);
    fs::remove_file(aside[0].path.join("kit/zone/file")).unwrap();
    let swept = folders::sweep_set_aside(&m.f.common);
    assert_eq!(swept.deleted, vec![aside[0].path.clone()]);
    assert!(swept.left.is_empty());
    assert!(!aside[0].path.exists());
    assert!(!aside[0].file.exists());
}

#[test]
fn sweep_leaves_an_open_intents_folder_alone() {
    let m = Removal::new();
    let path = m.folder.parent().unwrap().join(".removable.wuji-set-aside.open-test");
    let file = m.f.common.join("wuji/set-aside/open-test");
    fs::create_dir_all(&path).unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(path.join("data"), b"keep\n").unwrap();
    let op = oplog::Op { op_id: oplog::new_op_id(), key: "open-test".into(), kind: "folder-remove".into(), actor: ACTOR.into(), reason: "test".into(), at: oplog::unix_now(), moves: vec![] };
    fs::write(&file, format!("op_id {}\nkey {}\nfolder {}\nset_aside {}\n", op.op_id, op.key, m.folder.display(), path.display())).unwrap();
    oplog::apply_protected_with_step(&m.f.git, &m.f.common, &op, &[], &[], || {
        let swept = folders::sweep_set_aside(&m.f.common);
        assert!(swept.deleted.is_empty());
        assert!(swept.left.is_empty());
        assert_eq!(fs::read(path.join("data")).unwrap(), b"keep\n");
        assert!(file.exists());
        Ok(())
    }).unwrap();
}

#[test]
fn keep_sets_aside_dropped_attempts() {
    let a = Attempts::with(2);
    let (_, _, aside) = caller(&a.f.git, &a.f.common, || folders::keep_set_aside(
        &a.f.git, "red", "one", 1, &[(1, true), (2, true)], ACTOR)).unwrap();
    assert_eq!(aside.len(), 2);
    for k in 1..=2 {
        assert!(!a.folder(k).exists());
        let paths = siblings(&a.folder(k));
        assert_eq!(paths.len(), 1);
        assert!(aside.iter().any(|entry| entry.path == paths[0] && entry.file.exists()));
    }
    assert!(folders::finish_set_aside(&aside).is_empty());
    for entry in &aside { assert!(!entry.path.exists()); assert!(!entry.file.exists()); }
    assert!(set_aside_files(&a.f.common).is_empty());
}

#[test]
fn drop_attempts_sets_aside_each_folder() {
    let a = Attempts::with(2);
    let (dropped, aside) = caller(&a.f.git, &a.f.common, || folders::drop_attempts_set_aside(
        &a.f.git, "red", "one", &[(1, true), (2, true)], ACTOR)).unwrap();
    assert_eq!(dropped, vec![1, 2]);
    assert_eq!(aside.len(), 2);
    for k in 1..=2 {
        assert!(!a.folder(k).exists());
        let paths = siblings(&a.folder(k));
        assert_eq!(paths.len(), 1);
        assert!(aside.iter().any(|entry| entry.path == paths[0] && entry.file.exists()));
    }
    assert!(folders::finish_set_aside(&aside).is_empty());
    for entry in &aside { assert!(!entry.path.exists()); assert!(!entry.file.exists()); }
    assert!(set_aside_files(&a.f.common).is_empty());
}
