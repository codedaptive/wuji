// codechi:test zit
use super::attempt_support::{trysnap_ref, try_ref, Attempts};
use super::maintenance_support::{edit_volume, ACTOR};
use crate::support::folder_log;
use crate::NO_WAIT;
use folders::record::record_path;
use std::path::PathBuf;
use wuji_types::{FolderError, LockError, LockName, LockRecord, RemakeStopped};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};

#[test]
fn remake_refuses_an_orphan_on_an_unmounted_volume_without_changes() {
    let a = Attempts::with(1);
    let snap = a.trysnap(1, true);
    a.orphan(1);
    let folder = a.folder(1);
    let volume = a.f.files.volume_of(&folder).unwrap();
    let record = record_path(&a.f.git.git_dir(&folder).unwrap());
    edit_volume(&a.f, &record, volume, Some(volume.checked_add(1).unwrap()));
    a.f.files.remove_tree(&folder).unwrap();
    let before = a.state();
    match a.remake() {
        Err(RemakeStopped { remade, error: FolderError::FolderUnreachable { path, why } }) => {
            assert!(remade.is_empty());
            assert_eq!(path, folder);
            assert!(!why.is_empty());
        }
        other => panic!("expected FolderUnreachable, got {other:?}"),
    }
    assert_eq!(a.f.git.read_ref(&try_ref(1)).unwrap(), None);
    assert_eq!(a.f.git.read_ref(&trysnap_ref(1)).unwrap(), Some(snap));
    assert_eq!(a.state(), before);
}

#[test]
fn an_orphan_with_a_trysnap_but_no_folder_record_is_not_a_folder_naming_it_with_nothing_changed() {
    let a = Attempts::with(1);
    let snap = a.trysnap(1, true);
    a.orphan(1);
    let folder = a.folder(1);
    assert!(a.f.files.remove_file(&record_path(&a.f.git.git_dir(&folder).unwrap())).unwrap());
    let before = a.state();
    let index = a.f.git.index_tree(&folder).unwrap();
    let status = a.f.git.status_paths(&folder).unwrap();
    match a.remake() {
        Err(RemakeStopped { remade, error: FolderError::NotAFolder { path, .. } }) => {
            assert!(remade.is_empty());
            assert_eq!(path, folder);
        }
        other => panic!("expected NotAFolder, got {other:?}"),
    }
    assert_eq!(a.f.git.read_ref(&try_ref(1)).unwrap(), None);
    assert_eq!(a.f.git.read_ref(&trysnap_ref(1)).unwrap(), Some(snap));
    assert_eq!(a.state(), before);
    assert_eq!(a.f.git.index_tree(&folder).unwrap(), index);
    assert_eq!(a.f.git.status_paths(&folder).unwrap(), status);
}

fn two_orphans() -> Attempts {
    let a = Attempts::with(2);
    for k in 1..=2 {
        a.trysnap(k, true);
        a.orphan(k);
    }
    a
}

fn record_of(a: &Attempts, k: u32) -> PathBuf {
    record_path(&a.f.git.git_dir(&a.folder(k)).unwrap())
}

fn holder() -> LockRecord {
    LockRecord { start: None, pid: 42, host: "other-host".into(), key: "other-command".into(), since: 123 }
}

struct Row {
    case: &'static str,
    arrange: fn(&Attempts),
    refused: fn(&Attempts, &FolderError) -> bool,
}

#[test]
fn a_refusal_before_the_first_remake_leaves_every_orphan_and_index_as_it_was() {
    let rows = [
        Row {
            case: "folders lock held",
            arrange: |a| a.f.log.hold_lock(&LockName::Folders, holder()),
            refused: |_, error| matches!(error, FolderError::Lock(LockError::Held { holder: actual, .. }) if *actual == holder()),
        },
        Row {
            case: "second record invalid",
            arrange: |a| a.f.files.write_whole(&record_of(a, 2), b"not a record\n").unwrap(),
            refused: |a, error| matches!(error, FolderError::Record { path, .. } if *path == record_of(a, 2)),
        },
    ];
    for Row { case, arrange, refused } in rows {
        let a = two_orphans();
        arrange(&a);
        let indexes = || [1, 2].map(|k| a.f.git.index_tree(&a.folder(k)).unwrap());
        let before = (a.state(), indexes(), a.f.files.tree());
        let stopped = folders::remake_orphans(a.f.git, folder_log!(a.f), &*a.f.files, "red", "one", ACTOR, NO_WAIT).unwrap_err();
        assert!(refused(&a, &stopped.error), "{case}: {stopped:?}");
        assert!(stopped.remade.is_empty(), "{case}: {stopped:?}");
        assert_eq!((a.state(), indexes(), a.f.files.tree()), before, "{case}");
    }
}

fn stop_at_the_second(a: &Attempts, refused: fn(&Attempts, &FolderError) -> bool) {
    let stopped = a.remake().unwrap_err();
    assert!(refused(a, &stopped.error), "{stopped:?}");
    assert_eq!(stopped.remade, vec![a.folder(1)]);
    assert!(a.f.git.read_ref(&try_ref(1)).unwrap().is_some());
    assert_eq!(a.f.git.read_ref(&try_ref(2)).unwrap(), None);
}

#[test]
fn a_record_gone_after_the_checks_is_removed_meanwhile_with_that_folder_untouched() {
    let a = two_orphans();
    let folder = a.folder(2);
    let files = || a.f.files.tree().into_iter().filter(|(path, _)| path.starts_with(&folder)).collect::<Vec<_>>();
    let before = (a.f.git.index_tree(&folder).unwrap(), a.f.git.sparse_list(&folder).unwrap(), files());
    a.f.files.vanish_before_read(&record_of(&a, 2), 3);
    stop_at_the_second(&a, |a, error| matches!(error, FolderError::RemovedMeanwhile { folder } if *folder == a.folder(2)));
    assert_eq!((a.f.git.index_tree(&folder).unwrap(), a.f.git.sparse_list(&folder).unwrap(), files()), before);
}

#[test]
fn a_folder_lock_release_failure_comes_before_the_branch_op_and_leaves_an_orphan_the_repeat_remakes() {
    let a = two_orphans();
    let folder = a.folder(2);
    let snap = a.f.git.read_ref(&trysnap_ref(2)).unwrap().unwrap();
    let tree = a.f.git.tree_of(&snap).unwrap();
    assert_ne!(a.f.git.index_tree(&folder).unwrap(), tree);
    a.f.log.fail_release_once(LockName::Folder("try-2".into()), LockError::NotOurs { path: "folder-try-2.lock".into(), holder: None });
    stop_at_the_second(&a, |_, error| matches!(error, FolderError::Lock(LockError::NotOurs { .. })));
    assert_eq!(a.f.git.index_tree(&folder).unwrap(), tree);
    assert_eq!(a.remake().unwrap(), vec![folder]);
    assert!(a.f.git.read_ref(&try_ref(2)).unwrap().is_some());
}
