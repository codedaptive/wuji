// codechi:test zit
use super::attempt_support::{worktrees, Attempts};
use super::maintenance_support::{caller, Removal, ACTOR, ORIGIN};
use super::set_aside_support::{set_aside_files, siblings};
use crate::support::{folder_log, write, Fixture};
use folders::{FolderError, Removed, SetAside};
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, LogOps};
use wuji_types::{FsEntryKind, GitError, Op, OpPhase};

pub(super) fn gone(f: &Fixture, path: &Path) -> bool {
    f.files.entry(path).unwrap().is_none()
}

pub(super) fn is_folder(f: &Fixture, path: &Path) -> bool {
    f.files.entry(path).unwrap().is_some_and(|entry| entry.kind == FsEntryKind::Folder)
}

fn remove_set_aside(m: &Removal) -> Result<(Removed, Vec<SetAside>), FolderError> {
    caller(&m.f, || folders::remove_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, true, &[], None, &|_: &Path| false, ORIGIN, ACTOR, crate::FOLDERS_WAIT))
}

fn assert_attempts_set_aside_then_finished(a: &Attempts, aside: &[SetAside]) {
    assert_eq!(aside.len(), 2);
    for k in 1..=2 {
        assert!(gone(&a.f, &a.folder(k)));
        let paths = siblings(&a.f, &a.folder(k));
        assert_eq!(paths.len(), 1);
        assert!(aside.iter().any(|entry| entry.path == paths[0] && !gone(&a.f, &entry.file)));
    }
    assert!(folders::finish_set_aside(&*a.f.files, aside).is_empty());
    for entry in aside { assert!(gone(&a.f, &entry.path)); assert!(gone(&a.f, &entry.file)); }
    assert!(set_aside_files(&a.f).is_empty());
}

#[test]
fn remove_present_sets_aside_until_finished() {
    let m = Removal::new();
    let start = m.f.log.read_valued_log().unwrap().records.len();
    let (removed, aside) = remove_set_aside(&m).unwrap();
    assert_eq!(removed, Removed::Present { kept: None });
    assert_eq!(aside.len(), 1);
    let a = &aside[0];
    assert!(gone(&m.f, &m.folder));
    assert_eq!(siblings(&m.f, &m.folder), vec![a.path.clone()]);
    assert_eq!(m.f.files.read(&a.path.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    assert_eq!(set_aside_files(&m.f), vec![a.file.clone()]);
    let name = a.file.file_name().unwrap().to_str().unwrap();
    assert_eq!(a.path, m.folder.parent().unwrap().join(format!(".removable.wuji-set-aside.{name}")));
    let records = m.f.log.read_valued_log().unwrap().records;
    let intent = records[start..].iter().find(|r| r.record.kind == "folder-remove" && r.record.phase == OpPhase::Intent).unwrap();
    assert!(intent.values.contains(&("folder.1.set_aside".into(), a.path.display().to_string())));
    let record = String::from_utf8(m.f.files.read(&a.file).unwrap().unwrap()).unwrap();
    assert_eq!(record, format!("op_id {}\nkey {}\nfolder {}\nset_aside {}\n", intent.record.op_id, intent.record.key, m.folder.display(), a.path.display()));
    assert!(!worktrees(m.f.git).iter().any(|(path, _)| *path == m.folder || *path == a.path));
    assert!(folders::finish_set_aside(&*m.f.files, &aside).is_empty());
    assert!(gone(&m.f, &a.path));
    assert!(gone(&m.f, &a.file));
    assert!(set_aside_files(&m.f).is_empty());
}

#[test]
fn remove_refuses_untracked_file_without_moving_folder() {
    let m = Removal::new();
    write(&m.f, &m.folder, "kit/zone/untracked", b"unsaved\n");
    let before_worktrees = worktrees(m.f.git);
    let lock = m.git_dir.join("locked");
    assert_eq!(m.f.files.read(&lock).unwrap().unwrap(), b"ccwuji folder\n");
    let FolderError::MoveRefused { path, paths } = remove_set_aside(&m).unwrap_err() else { panic!("expected MoveRefused") };
    assert_eq!(path, m.folder);
    assert_eq!(paths, vec![PathBuf::from("kit/zone/untracked")]);
    assert_eq!(m.f.files.read(&m.folder.join("kit/zone/untracked")).unwrap().unwrap(), b"unsaved\n");
    assert_eq!(m.f.files.read(&m.folder.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    assert_eq!(worktrees(m.f.git), before_worktrees);
    assert_eq!(m.f.files.read(&lock).unwrap().unwrap(), b"ccwuji folder\n");
    assert!(siblings(&m.f, &m.folder).is_empty());
    assert!(set_aside_files(&m.f).is_empty());
}

#[test]
fn remove_with_modules_runs_gits_remove_in_place_which_refuses() {
    let m = Removal::new();
    m.f.files.create_dir_all(&m.git_dir.join("modules")).unwrap();
    let refusal = GitError::refusal(vec![], "the worktree holds submodules");
    m.f.git.fail_once("worktree_remove", refusal.clone());
    let before_worktrees = worktrees(m.f.git);
    let lock = m.git_dir.join("locked");
    let FolderError::Git(error) = remove_set_aside(&m).unwrap_err() else { panic!("expected git refusal") };
    assert_eq!(error, refusal);
    assert!(is_folder(&m.f, &m.folder));
    assert_eq!(m.f.files.read(&m.folder.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    assert_eq!(worktrees(m.f.git), before_worktrees);
    assert_eq!(m.f.files.read(&lock).unwrap().unwrap(), b"ccwuji folder\n");
    assert!(siblings(&m.f, &m.folder).is_empty());
    assert!(set_aside_files(&m.f).is_empty());
}

fn remove_with_module_links(hops: usize, target_exists: bool, set_aside: bool) {
    let m = Removal::new();
    for index in 0..hops {
        let link = if index == 0 { "modules".to_string() } else { format!("m{index}") };
        let target = format!("m{}", index + 1);
        m.f.files.make_link(Path::new(&target), &m.git_dir.join(link));
    }
    if target_exists { m.f.files.create_dir_all(&m.git_dir.join(format!("m{hops}"))).unwrap(); }
    let (_, aside) = remove_set_aside(&m).unwrap();
    assert_eq!(aside.len(), usize::from(set_aside));
    if set_aside {
        assert_eq!(siblings(&m.f, &m.folder), vec![aside[0].path.clone()]);
        assert!(is_folder(&m.f, &aside[0].path));
    } else {
        assert!(siblings(&m.f, &m.folder).is_empty());
    }
    assert!(folders::finish_set_aside(&*m.f.files, &aside).is_empty());
}

macro_rules! module_rows {
    ($($name:ident: $hops:expr, $exists:expr, $aside:expr;)*) => {$ (
        #[test]
        fn $name() { remove_with_module_links($hops, $exists, $aside); }
    )*};
}
module_rows! {
    ff_fs_modules_link_to_folder: 1, true, false;
    ff_fs_modules_dangling: 1, false, true;
    ff_fs_modules_40_hops: 40, true, false;
    ff_fs_modules_41_hops: 41, true, true;
}

fn sweep_unreadable_record(vanish: bool, why: &str) {
    let m = Removal::new();
    let file = m.f.common.join("wuji/set-aside/unreadable");
    m.f.files.write_whole(&file, &[0xff]).unwrap();
    if vanish { m.f.files.vanish_before_read(&file, 1); }
    let swept = folders::sweep_set_aside(m.f.git, folder_log!(m.f), &*m.f.files).unwrap();
    assert!(swept.deleted.is_empty());
    assert_eq!(swept.left.len(), 1);
    assert_eq!(swept.left[0].path, file);
    assert_eq!(swept.left[0].why, why);
}

macro_rules! unreadable_rows {
    ($($name:ident: $vanish:expr, $why:expr;)*) => {$ (
        #[test]
        fn $name() { sweep_unreadable_record($vanish, $why); }
    )*};
}
unreadable_rows! {
    ff_fs_sweep_invalid_utf8: false, "stream did not contain valid UTF-8";
    ff_fs_sweep_vanished_record: true, "entity not found";
}

#[test]
fn sweep_finishes_an_interrupted_deletion() {
    let m = Removal::new();
    let (_, aside) = remove_set_aside(&m).unwrap();
    assert_eq!(aside.len(), 1);
    m.f.files.remove_file(&aside[0].path.join("kit/zone/file")).unwrap();
    let swept = folders::sweep_set_aside(m.f.git, folder_log!(m.f), &*m.f.files).unwrap();
    assert_eq!(swept.deleted, vec![aside[0].path.clone()]);
    assert!(swept.left.is_empty());
    assert!(gone(&m.f, &aside[0].path));
    assert!(gone(&m.f, &aside[0].file));
}

#[test]
fn sweep_leaves_set_aside_untouched_when_common_dir_fails() {
    let m = Removal::new();
    let (_, aside) = remove_set_aside(&m).unwrap();
    assert_eq!(aside.len(), 1);
    m.f.git.fail_once("common_dir", GitError::refusal(vec![], "not a git repository"));
    let result = folders::sweep_set_aside(m.f.git, folder_log!(m.f), &*m.f.files);
    assert!(matches!(result, Err(FolderError::Git(_))));
    assert!(is_folder(&m.f, &aside[0].path));
    assert!(!gone(&m.f, &aside[0].file));
    assert_eq!(m.f.files.read(&aside[0].path.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
}

#[test]
fn sweep_leaves_an_open_intents_folder_alone() {
    let m = Removal::new();
    let path = m.folder.parent().unwrap().join(".removable.wuji-set-aside.open-test");
    let file = m.f.common.join("wuji/set-aside/open-test");
    write(&m.f, &path, "data", b"keep\n");
    let op = Op {
        op_id: m.f.log.new_op_id(), key: "open-test".into(), kind: "folder-remove".into(), actor: ACTOR.into(),
        reason: "test".into(), at: m.f.log.unix_now(), moves: vec![],
    };
    let record = format!("op_id {}\nkey {}\nfolder {}\nset_aside {}\n", op.op_id, op.key, m.folder.display(), path.display());
    m.f.files.write_whole(&file, record.as_bytes()).unwrap();
    m.f.log.set_open_intent(&op, &[]);
    let swept = folders::sweep_set_aside(m.f.git, folder_log!(m.f), &*m.f.files).unwrap();
    assert!(swept.deleted.is_empty());
    assert!(swept.left.is_empty());
    assert_eq!(m.f.files.read(&path.join("data")).unwrap().unwrap(), b"keep\n");
    assert!(!gone(&m.f, &file));
}

#[test]
fn keep_sets_aside_dropped_attempts() {
    let a = Attempts::with(2);
    let (_, _, aside) = caller(&a.f, || folders::keep_set_aside(
        a.f.git, folder_log!(a.f), &*a.f.files, "red", "one", 1, &[(1, true), (2, true)], ACTOR, crate::FOLDERS_WAIT)).unwrap();
    assert_attempts_set_aside_then_finished(&a, &aside);
}

#[test]
fn drop_attempts_sets_aside_each_folder() {
    let a = Attempts::with(2);
    let (dropped, aside) = caller(&a.f, || folders::drop_attempts_set_aside(
        a.f.git, folder_log!(a.f), &*a.f.files, "red", "one", &[(1, true), (2, true)], ACTOR, crate::FOLDERS_WAIT)).unwrap();
    assert_eq!(dropped, vec![1, 2]);
    assert_attempts_set_aside_then_finished(&a, &aside);
}
