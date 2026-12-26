// codechi:test zit
use super::attempt_support::{worktrees, Attempts};
use super::maintenance_support::{caller, child, refs, Removal, ACTOR, BRANCH, ORIGIN, SNAP};
use super::set_aside_support::{set_aside_files, siblings};
use crate::support::{folder_log, write, Fixture};
use wuji_types::{FolderError, FsEntryKind, GitError, Op, OpPhase, OplogError, Removed, SetAside, SetAsideSwept};
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use system_memory::{Memory, Method};
use wuji_api::{FileSystem, LogOps};

pub(super) fn gone(f: &Fixture, path: &Path) -> bool {
    f.files.entry(path).unwrap().is_none()
}

pub(super) fn is_folder(f: &Fixture, path: &Path) -> bool {
    f.files.entry(path).unwrap().is_some_and(|entry| entry.kind == FsEntryKind::Folder)
}

fn remove_set_aside(m: &Removal) -> Result<(Removed, Vec<SetAside>), FolderError> {
    caller(&m.f, || folders::remove_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, true, &[], None, &|_: &Path| false, Some(ORIGIN), ACTOR, crate::FOLDERS_WAIT))
}

fn one_set_aside(m: &Removal) -> SetAside {
    let (_, aside) = remove_set_aside(m).unwrap();
    assert_eq!(aside.len(), 1);
    aside.into_iter().next().unwrap()
}

fn sweep(m: &Removal) -> SetAsideSwept {
    folders::sweep_set_aside(m.f.git, folder_log!(m.f), &*m.f.files).unwrap()
}

fn assert_git_refusal_leaves_the_folder_in_place(m: &Removal) {
    m.f.files.write_whole(&m.git_dir.join("gitdir"), b"worktree/.git\n").unwrap();
    let refusal = GitError::refusal(vec![], "the worktree cannot be removed");
    m.f.git.fail_once("worktree_remove", refusal.clone());
    let before_worktrees = worktrees(m.f.git);
    let before_refs = refs(m.f.git);
    let lock = m.git_dir.join("locked");
    let FolderError::Git(error) = remove_set_aside(m).unwrap_err() else { panic!("expected git refusal") };
    assert_eq!(error, refusal);
    assert!(is_folder(&m.f, &m.folder));
    assert_eq!(m.f.files.read(&m.folder.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    assert_eq!(worktrees(m.f.git), before_worktrees);
    assert_eq!(refs(m.f.git), before_refs);
    assert_eq!(m.f.files.read(&lock).unwrap().unwrap(), b"ccwuji folder\n");
    assert!(siblings(&m.f, &m.folder).is_empty());
    assert!(set_aside_files(&m.f).is_empty());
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
    assert_eq!(record, format!("op_id {}\nkey {}\nfolder {}\nset_aside {}\n", intent.record.op_id, intent.record.key, m.f.files.realpath_forgiving(&m.folder).display(), a.path.display()));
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
    assert_git_refusal_leaves_the_folder_in_place(&m);
}

#[test]
fn git_refusal_after_the_rename_puts_the_folder_back_with_nothing_set_aside() {
    assert_git_refusal_leaves_the_folder_in_place(&Removal::new());
}

#[test]
fn failed_put_back_names_the_set_aside_folder_and_keeps_it() {
    let m = Removal::new();
    m.f.files.write_whole(&m.git_dir.join("gitdir"), b"worktree/.git\n").unwrap();
    m.f.files.fail_once_after(Method::Rename, 1, ErrorKind::PermissionDenied.into());
    m.f.git.fail_once("worktree_remove", GitError::refusal(vec![], "the worktree cannot be removed"));
    let error = remove_set_aside(&m).unwrap_err();
    let paths = siblings(&m.f, &m.folder);
    assert_eq!(paths.len(), 1);
    let FolderError::Io { path, source } = error else { panic!("expected Io: {error:?}") };
    assert_eq!(path, paths[0]);
    assert_eq!(source.kind(), ErrorKind::PermissionDenied);
    assert!(set_aside_files(&m.f).is_empty());
    assert!(is_folder(&m.f, &paths[0]));
    assert!(worktrees(m.f.git).iter().any(|(path, _)| *path == m.folder));
    assert_eq!(m.f.files.read(&m.git_dir.join("locked")).unwrap().unwrap(), b"ccwuji folder\n");
}

#[test]
fn partly_removed_after_rename_reports_where_the_folder_remains() {
    for fail_put_back in [false, true] {
        let m = Removal::new();
        m.snapshot();
        let before_refs = refs(m.f.git);
        if fail_put_back {
            m.f.files.fail_once_after(Method::Rename, 1, ErrorKind::PermissionDenied.into());
        }
        m.f.git.fail_once("worktree_remove", GitError::refusal(vec![], "the worktree cannot be removed"));
        let error = remove_set_aside(&m).unwrap_err();
        let paths = siblings(&m.f, &m.folder);
        let expected_path = if fail_put_back {
            assert_eq!(paths.len(), 1);
            paths[0].clone()
        } else {
            assert!(paths.is_empty());
            m.folder.clone()
        };
        let FolderError::PartlyRemoved { path, left } = error else { panic!("expected PartlyRemoved: {error:?}") };
        assert_eq!(path, expected_path, "fail_put_back={fail_put_back}");
        assert_eq!(left, ["Cargo.toml", "README", "kit"].map(PathBuf::from), "fail_put_back={fail_put_back}");
        assert!(set_aside_files(&m.f).is_empty());
        assert!(m.f.files.read(&m.git_dir.join("locked")).unwrap().is_none());
        assert_eq!(refs(m.f.git), before_refs);
    }
}

#[test]
fn remove_refuses_conflicted_changed_and_untracked_paths_together() {
    let m = Removal::new();
    m.f.git.mark_unmerged(&m.folder, &["kit/zone/conflict"]).unwrap();
    write(&m.f, &m.folder, "kit/zone/file", b"changed\n");
    write(&m.f, &m.folder, "kit/zone/untracked", b"unsaved\n");
    let FolderError::MoveRefused { path, mut paths } = remove_set_aside(&m).unwrap_err() else { panic!("expected MoveRefused") };
    paths.sort();
    assert_eq!(path, m.folder);
    assert_eq!(paths, ["kit/zone/conflict", "kit/zone/file", "kit/zone/untracked"].map(PathBuf::from));
    assert!(is_folder(&m.f, &m.folder));
    assert!(siblings(&m.f, &m.folder).is_empty());
    assert!(set_aside_files(&m.f).is_empty());
}

#[test]
fn remove_in_place_when_the_folder_cannot_be_renamed_leaves_no_record() {
    let m = Removal::new();
    m.f.files.fail_once(Method::Rename, ErrorKind::PermissionDenied.into());
    assert_eq!(remove_set_aside(&m).unwrap(), (Removed::Present { kept: None }, vec![]));
    assert!(gone(&m.f, &m.folder));
    assert!(!worktrees(m.f.git).iter().any(|(path, _)| *path == m.folder));
    assert!(siblings(&m.f, &m.folder).is_empty());
    assert!(set_aside_files(&m.f).is_empty());
}

#[test]
fn remove_with_a_nested_pin_runs_gits_remove_in_place() {
    let m = Removal::new();
    m.f.git.plant_nested_pin(&m.folder, "nested", &m.f.head).unwrap();
    assert_eq!(remove_set_aside(&m).unwrap(), (Removed::Present { kept: None }, vec![]));
    assert!(gone(&m.f, &m.folder));
    assert!(!worktrees(m.f.git).iter().any(|(path, _)| *path == m.folder));
    assert!(siblings(&m.f, &m.folder).is_empty());
    assert!(set_aside_files(&m.f).is_empty());
}

#[test]
fn remove_whose_refs_moved_after_the_step_leaves_the_files_for_the_sweep() {
    let m = Removal::new();
    m.snapshot();
    let other = child(&m.f, "newer snapshot");
    m.f.git.move_ref_before("update_refs", 0, SNAP, Some(other.clone()));
    let error = remove_set_aside(&m).unwrap_err();
    assert!(matches!(&error, FolderError::RemovedRefsLeft { path, branch, moved, at }
        if *path == m.folder && branch == BRANCH && moved == SNAP && at.as_ref() == Some(&other)), "{error:?}");
    let left = siblings(&m.f, &m.folder);
    assert_eq!(left.len(), 1);
    assert_eq!(m.f.files.read(&left[0].join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    assert_eq!(set_aside_files(&m.f).len(), 1);
    let swept = sweep(&m);
    assert_eq!(swept.deleted, left);
    assert!(swept.left.is_empty());
    assert!(gone(&m.f, &left[0]));
    assert!(set_aside_files(&m.f).is_empty());
}

fn finishing(files: &Memory, names: [&str; 3]) -> [SetAside; 3] {
    names.map(|name| {
        let entry = SetAside { path: Path::new("/finish").join(name), file: Path::new("/finish/records").join(name) };
        files.write_whole(&entry.file, b"record\n").unwrap();
        entry
    })
}

#[test]
fn finish_deletes_links_unfollowed_and_a_missing_path_leaves_no_failure() {
    let files = Memory::new();
    let kept = Path::new("/finish/outside/keep");
    files.write_whole(kept, b"keep\n").unwrap();
    let aside = finishing(&files, ["link", "folder", "missing"]);
    files.make_link(Path::new("outside"), &aside[0].path);
    files.write_whole(&aside[1].path.join("inner"), b"inner\n").unwrap();
    files.make_link(Path::new("../outside"), &aside[1].path.join("out"));
    assert!(folders::finish_set_aside(&files, &aside).is_empty());
    for entry in &aside {
        assert!(files.entry(&entry.path).unwrap().is_none(), "{entry:?}");
        assert!(files.entry(&entry.file).unwrap().is_none(), "{entry:?}");
    }
    assert_eq!(files.read(kept).unwrap().unwrap(), b"keep\n");
}

#[test]
fn finish_goes_on_past_failures_and_names_each_with_its_record_kept() {
    let files = Memory::new();
    let aside = finishing(&files, ["first", "second", "third"]);
    for entry in &aside { files.write_whole(&entry.path.join("data"), b"data\n").unwrap(); }
    files.fail_once(Method::RemoveTree, ErrorKind::PermissionDenied.into());
    files.fail_entry_at(aside[2].path.clone(), ErrorKind::PermissionDenied);
    let left = folders::finish_set_aside(&files, &aside);
    assert_eq!(left.iter().map(|l| &l.path).collect::<Vec<_>>(), [&aside[0].path, &aside[2].path]);
    for l in &left { assert_eq!(l.why, "permission denied"); }
    for (entry, stays) in aside.iter().zip([true, false, true]) {
        assert_eq!(files.read(&entry.path.join("data")).unwrap().is_some(), stays, "{entry:?}");
        assert_eq!(files.read(&entry.file).unwrap().is_some(), stays, "{entry:?}");
    }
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
fn sweep_goes_on_past_unreadable_records() {
    let m = Removal::new();
    let aside = one_set_aside(&m);
    let bad = ["a-bad", "z-bad"].map(|name| m.f.common.join("wuji/set-aside").join(name));
    for file in &bad { m.f.files.write_whole(file, b"not a record\n").unwrap(); }
    let swept = sweep(&m);
    assert_eq!(swept.deleted, vec![aside.path]);
    assert_eq!(swept.left.iter().map(|l| &l.path).collect::<Vec<_>>(), [&bad[0], &bad[1]]);
    assert_eq!(set_aside_files(&m.f), bad);
}

#[test]
fn sweep_deletes_a_closed_ops_folder_while_another_op_with_its_key_is_open() {
    let m = Removal::new();
    let aside = one_set_aside(&m);
    let open = Op {
        op_id: m.f.log.new_op_id(), key: format!("folders:remove:{BRANCH}@{}", m.f.head), kind: "folder-remove".into(),
        actor: ACTOR.into(), reason: "test".into(), at: m.f.log.unix_now(), moves: vec![],
    };
    let record = String::from_utf8(m.f.files.read(&aside.file).unwrap().unwrap()).unwrap();
    assert!(record.contains(&format!("\nkey {}\n", open.key)), "{record}");
    m.f.log.set_open_intent(&open, &[]);
    let swept = sweep(&m);
    assert_eq!(swept.deleted, vec![aside.path]);
    assert!(swept.left.is_empty());
    assert!(set_aside_files(&m.f).is_empty());
}

#[test]
fn sweep_drops_the_record_of_a_missing_path_and_deletes_a_link_unfollowed() {
    for link in [false, true] {
        let m = Removal::new();
        let aside = one_set_aside(&m);
        let outside = m.f.top.join("outside");
        write(&m.f, &outside, "keep", b"keep\n");
        m.f.files.remove_tree(&aside.path).unwrap();
        if link { m.f.files.make_link(Path::new("outside"), &aside.path); }
        let swept = sweep(&m);
        assert_eq!(swept.deleted, if link { vec![aside.path.clone()] } else { vec![] });
        assert!(swept.left.is_empty(), "link={link}");
        assert!(gone(&m.f, &aside.path), "link={link}");
        assert!(gone(&m.f, &aside.file), "link={link}");
        assert_eq!(m.f.files.read(&outside.join("keep")).unwrap().unwrap(), b"keep\n", "link={link}");
    }
}

#[test]
fn sweep_names_each_failure_in_left_and_keeps_the_record() {
    for case in ["list", "open intent", "delete", "record"] {
        let m = Removal::new();
        let aside = one_set_aside(&m);
        let denied = || Error::from(ErrorKind::PermissionDenied);
        let named = match case {
            "list" => {
                m.f.files.fail_once(Method::List, denied());
                m.f.common.join("wuji/set-aside")
            }
            "open intent" => {
                m.f.log.fail_once("open_intent", OplogError::Git(GitError::refusal(vec![], "log read refused")));
                aside.file.clone()
            }
            "delete" => {
                m.f.files.fail_once(Method::RemoveTree, denied());
                aside.path.clone()
            }
            _ => {
                m.f.files.fail_once(Method::RemoveFile, denied());
                aside.path.clone()
            }
        };
        let swept = sweep(&m);
        assert!(swept.deleted.is_empty(), "{case}");
        assert_eq!(swept.left.iter().map(|l| &l.path).collect::<Vec<_>>(), [&named], "{case}");
        assert!(!swept.left[0].why.is_empty(), "{case}");
        assert!(!gone(&m.f, &aside.file), "{case}");
        assert_eq!(gone(&m.f, &aside.path), case == "record", "{case}");
    }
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
