// codechi:test zit
use super::attempt_support::{try_ref, trysnap_ref, worktrees, Attempts, REQ_REF};
use super::maintenance_support::{caller, child, observe, records, refs, Removal, ACTOR, BRANCH, SNAP};
use super::set_aside::gone;
use super::set_aside_support::{set_aside_files, siblings};
use crate::support::{commit, folder_log, set_ref, write, Fixture};
use crate::{FOLDERS_WAIT, NO_WAIT};
use wuji_types::{Dropped, FolderError, GitError, LockError, LockName, LockRecord, LockWait, Oid, OpPhase, SetAside};
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs};

fn save_snapshot(m: &Removal, tip: &Oid) -> Oid {
    let tree = m.local.snapshot_tree_excluding(tip, &[]).unwrap();
    let snap = m.f.git.commit_tree(&tree, std::slice::from_ref(tip), "snapshot", None, None).unwrap();
    set_ref(m.f.git, SNAP, None, &snap);
    snap
}

#[test]
fn remove_content_force_unsaved_unjoined_keeps_branch_and_snapshot() {
    let m = Removal::new();
    write(&m.f, &m.folder, "kit/zone/file", b"committed request work\n");
    let tip = commit(&m.f, &m.folder, "unjoined request");
    write(&m.f, &m.folder, "kit/zone/unsaved", b"unsaved work\n");
    let snap = save_snapshot(&m, &tip);
    let (dropped, aside) = caller(&m.f, || folders::force_remove_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, ACTOR, crate::FOLDERS_WAIT)).unwrap();
    let Dropped::Kept { branch: Some(branch), snapshot: Some(snapshot) } = dropped else {
        panic!("force must keep branch and snapshot");
    };
    assert!(branch.starts_with("refs/wuji/dropped/red/one/"));
    assert!(branch.ends_with("/branch"));
    assert_eq!(snapshot, format!("{}/snapshot", branch.strip_suffix("/branch").unwrap()));
    let kept: Vec<_> = refs(m.f.git).into_keys()
        .filter(|name| name.starts_with("refs/wuji/dropped/red/one/"))
        .collect();
    assert_eq!(kept, vec![branch.clone(), snapshot.clone()]);
    assert_eq!(m.f.git.read_ref(&branch).unwrap(), Some(tip));
    assert_eq!(m.f.git.read_ref(&snapshot).unwrap(), Some(snap.clone()));
    let kept_tree = m.f.git.tree_of(&snap).unwrap();
    let unsaved = m.f.git.tree_entry(&kept_tree, Path::new("kit/zone/unsaved")).unwrap().unwrap();
    assert_eq!(m.f.git.object_bytes(&[unsaved]).unwrap(), vec![b"unsaved work\n".to_vec()]);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert!(gone(&m.f, &m.folder));
    assert_eq!(aside.len(), 1);
    assert!(!gone(&m.f, &aside[0].path.join("kit/zone/unsaved")));
    assert!(folders::finish_set_aside(&*m.f.files, &aside).is_empty());
    assert!(gone(&m.f, &aside[0].path));
    assert!(gone(&m.f, &aside[0].file));
}

fn force_keeps_snapshot(gone_folder: bool, branch_present: bool, snapshot_present: bool) {
    let m = Removal::new();
    if snapshot_present { m.snapshot(); }
    if !branch_present {
        set_ref(m.f.git, BRANCH, Some(&m.f.head), &Oid::parse(&"0".repeat(40)).unwrap());
    }
    if gone_folder { m.f.files.remove_tree(&m.folder).unwrap(); }
    let (dropped, aside) = caller(&m.f, || folders::force_remove_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, ACTOR, crate::FOLDERS_WAIT)).unwrap();
    if snapshot_present {
        let op = records(&m.f).into_iter().find(|r| r.kind == "folder-drop" && r.phase == OpPhase::Intent).unwrap();
        let prefix = format!("refs/wuji/dropped/red/one/{}", op.op_id);
        let branch = branch_present.then(|| format!("{prefix}/branch"));
        let snapshot = format!("{prefix}/snapshot");
        assert_eq!(dropped, Dropped::Kept { branch: branch.clone(), snapshot: Some(snapshot.clone()) });
        if let Some(branch) = branch { assert_eq!(m.f.git.read_ref(&branch).unwrap(), Some(m.f.head.clone())); }
        assert_eq!(m.f.git.read_ref(&snapshot).unwrap(), Some(m.f.head.clone()));
    } else {
        assert_eq!(dropped, Dropped::Nothing);
    }
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(gone(&m.f, &m.folder));
    assert!(worktrees(m.f.git).iter().all(|(path, _)| *path != m.folder));
    assert!(folders::finish_set_aside(&*m.f.files, &aside).is_empty());
}

macro_rules! force_rows {
    ($($name:ident: $gone:expr, $branch:expr, $snapshot:expr;)*) => {$ (
        #[test]
        fn $name() { force_keeps_snapshot($gone, $branch, $snapshot); }
    )*};
}
force_rows! {
    ff_fs_force_present_branch_snapshot: false, true, true;
    ff_fs_force_gone_branch_snapshot: true, true, true;
    ff_fs_force_gone_snapshot_without_branch: true, false, true;
    ff_fs_force_present_snapshot_without_branch: false, false, true;
    ff_fs_force_without_branch_or_snapshot: false, false, false;
}

#[test]
fn remove_content_force_through_symlinked_parent() {
    let m = Removal::new();
    let link = m.f.top.join("parent-link");
    m.f.files.make_link(&m.f.top, &link);
    let (dropped, aside) = caller(&m.f, || folders::force_remove_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &link.join("removable"), ACTOR, crate::FOLDERS_WAIT)).unwrap();
    let Dropped::Kept { branch: Some(branch), snapshot: None } = dropped else {
        panic!("force must keep the branch");
    };
    assert!(branch.starts_with("refs/wuji/dropped/red/one/"));
    assert!(branch.ends_with("/branch"));
    assert_eq!(m.f.git.read_ref(&branch).unwrap(), Some(m.f.head.clone()));
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert!(gone(&m.f, &m.folder));
    assert_eq!(aside.len(), 1);
    assert!(folders::finish_set_aside(&*m.f.files, &aside).is_empty());
    assert!(gone(&m.f, &aside[0].path));
}

fn force(f: &Fixture, folder: &Path, wait: LockWait<'_>) -> Result<(Dropped, Vec<SetAside>), FolderError> {
    caller(f, || folders::force_remove_set_aside(f.git, folder_log!(f), &*f.files, folder, ACTOR, wait))
}

#[test]
fn force_on_an_attempt_keeps_its_try_branch_and_trysnap_and_leaves_the_request() {
    let a = Attempts::with(1);
    let snap = a.trysnap(1, true);
    let (dropped, aside) = force(&a.f, &a.folder(1), FOLDERS_WAIT).unwrap();
    let Dropped::Kept { branch: Some(branch), snapshot: Some(snapshot) } = dropped else {
        panic!("force must keep the attempt's branch and snapshot");
    };
    assert_eq!(a.f.git.read_ref(&branch).unwrap(), Some(a.f.head.clone()));
    assert_eq!(a.f.git.read_ref(&snapshot).unwrap(), Some(snap));
    assert_eq!(a.f.git.read_ref(&try_ref(1)).unwrap(), None);
    assert_eq!(a.f.git.read_ref(&trysnap_ref(1)).unwrap(), None);
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(a.f.head.clone()));
    assert!(gone(&a.f, &a.folder(1)));
    assert!(!gone(&a.f, &a.request));
    assert_eq!(aside.len(), 1);
}

#[test]
fn force_refuses_an_unreachable_folder_before_reading_any_ref() {
    let m = Removal::new();
    m.snapshot();
    m.f.files.fail_entry_at(m.folder.clone(), ErrorKind::PermissionDenied);
    let before = observe(&m);
    m.f.git.fail_once("read_ref", GitError::refusal(vec![], "a ref was read"));
    let error = force(&m.f, &m.folder, FOLDERS_WAIT).unwrap_err();
    assert!(matches!(&error, FolderError::FolderUnreachable { path, why } if *path == m.folder && !why.is_empty()), "{error:?}");
    assert!(m.f.git.read_ref(BRANCH).is_err());
    assert_eq!(observe(&m), before);
}

#[test]
fn force_refuses_an_unlisted_path_and_a_worktree_without_a_record() {
    let m = Removal::new();
    let unlisted = m.f.top.join("elsewhere");
    let before = observe(&m);
    let error = force(&m.f, &unlisted, FOLDERS_WAIT).unwrap_err();
    assert!(matches!(&error, FolderError::NotAFolder { path, .. } if *path == unlisted), "{error:?}");
    assert_eq!(observe(&m), before);
    assert!(m.f.files.remove_file(&m.git_dir.join("wuji-folder.json")).unwrap());
    let before = observe(&m);
    let error = force(&m.f, &m.folder, FOLDERS_WAIT).unwrap_err();
    assert!(matches!(&error, FolderError::NotAFolder { path, .. } if *path == m.folder), "{error:?}");
    assert_eq!(observe(&m), before);
}

#[test]
fn force_refuses_a_malformed_record_without_deleting_the_folder() {
    let m = Removal::new();
    m.snapshot();
    let record = folders::record::record_path(&m.git_dir);
    m.f.files.write_whole(&record, b"not json").unwrap();
    let before_refs = refs(m.f.git);
    let error = force(&m.f, &m.folder, FOLDERS_WAIT).unwrap_err();
    assert!(matches!(&error, FolderError::Record { path, .. } if *path == record), "{error:?}");
    assert!(m.f.git.worktree_list().unwrap().iter().any(|w| w.path == m.folder));
    assert!(m.f.files.entry(&m.folder).unwrap().is_some());
    assert!(set_aside_files(&m.f).is_empty());
    assert!(siblings(&m.f, &m.folder).is_empty());
    assert_eq!(refs(m.f.git), before_refs);
}

#[test]
fn force_is_refused_on_a_held_folder_lock_with_nothing_set_aside() {
    let m = Removal::new();
    m.snapshot();
    let holder = LockRecord { start: None, pid: 42, host: "other-host".into(), key: "force-lock-test".into(), since: 123 };
    m.f.log.hold_lock(&LockName::Folder("removable".into()), holder.clone());
    let before = observe(&m);
    let error = force(&m.f, &m.folder, NO_WAIT).unwrap_err();
    assert!(matches!(&error, FolderError::Lock(LockError::Held { holder: actual, .. }) if *actual == holder), "{error:?}");
    assert_eq!(observe(&m), before);
    assert!(siblings(&m.f, &m.folder).is_empty());
    assert!(set_aside_files(&m.f).is_empty());
}

#[test]
fn force_with_the_branch_moved_in_teardown_is_removed_refs_left_and_keeps_the_files() {
    let m = Removal::new();
    m.snapshot();
    let moved_to = child(&m.f, "later work");
    let mut expected = refs(m.f.git);
    expected.insert(BRANCH.into(), moved_to.clone());
    m.f.git.move_ref_before("worktree_remove", 0, BRANCH, Some(moved_to.clone()));
    let error = force(&m.f, &m.folder, FOLDERS_WAIT).unwrap_err();
    assert!(matches!(&error, FolderError::RemovedRefsLeft { path, branch, moved, at }
        if *path == m.folder && branch == BRANCH && moved == BRANCH && at.as_ref() == Some(&moved_to)), "{error:?}");
    assert_eq!(refs(m.f.git), expected);
    let aside = siblings(&m.f, &m.folder);
    assert_eq!(aside.len(), 1);
    assert_eq!(m.f.files.read(&aside[0].join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    assert_eq!(set_aside_files(&m.f).len(), 1);
}
