// codechi:test zit
use super::attempt_support::worktrees;
use super::every_support::Every;
use super::maintenance_support::{caller, edit_volume, records, refs, ACTOR, SNAP};
use super::set_aside::{gone, is_folder};
use super::set_aside_support::{set_aside_files, siblings};
use crate::support::{folder_log, set_ref, write, Fixture};
use wuji_types::{FolderError, LockError, LockName, LockRecord, Op, OpPhase, OpResult, Removed, SetAside};
use std::{collections::BTreeSet, path::PathBuf};
use wuji_api::{FileSystem, GitFolder, GitRepo, LogOps};

const KILLED: &str = "killed-worker";

fn remove_every(e: &Every) -> Result<(Vec<(PathBuf, Removed)>, Vec<SetAside>), FolderError> {
    caller(&e.a.f, || folders::remove_every_folder(e.a.f.git, folder_log!(e.a.f), &*e.a.f.files, ACTOR, crate::FOLDERS_WAIT))
}

#[test]
fn remove_every_orders_folders_preserves_refs_and_finishes_set_aside() {
    let e = Every::new(2);
    let f = &e.a.f;
    e.a.trysnaps(2);
    set_ref(f.git, SNAP, None, &f.head);
    let paths = e.paths();
    let volume = f.files.volume_of(&paths[1]).unwrap();
    f.files.remove_tree(&paths[1]).unwrap();
    let before_refs = refs(f.git);
    let start = records(f).len();
    let (removed, aside) = remove_every(&e).unwrap();
    assert_eq!(removed.iter().map(|(path, _)| path).collect::<Vec<_>>(), paths.iter().collect::<Vec<_>>());
    assert!(matches!(removed[0].1, Removed::Present { kept: None }));
    let Removed::Gone { kept: None, evidence } = &removed[1].1 else { panic!("expected Gone: {:?}", removed[1].1) };
    assert_eq!(evidence.record_volume, volume);
    assert_eq!(evidence.ancestor_volume, volume);
    assert_eq!(evidence.ancestor, paths[1].parent().unwrap());
    assert!(matches!(removed[2].1, Removed::Present { kept: None }));
    assert!(matches!(removed[3].1, Removed::Present { kept: None }));
    assert_eq!(aside.len(), 3);
    assert!(paths.iter().all(|path| gone(f, path)));
    assert!(worktrees(f.git).iter().all(|(path, _)| !paths.contains(path)));
    assert_eq!(refs(f.git), before_refs);
    let log = records(f);
    let added = &log[start..];
    assert_eq!(added.len(), 8);
    for pair in added.chunks_exact(2) {
        assert_eq!(pair[0].phase, OpPhase::Intent);
        assert_eq!(pair[1].phase, OpPhase::Done);
        assert_eq!(pair[1].result, Some(OpResult::Moved));
        assert_eq!(pair[0].op_id, pair[1].op_id);
        for record in pair {
            assert_eq!(record.kind, "folder-remove");
            assert!(record.key.starts_with("folders:remove-every:"));
            assert!(record.moves.is_empty());
        }
    }
    assert!(folders::finish_set_aside(&*f.files, &aside).is_empty());
    for item in &aside { assert!(gone(f, &item.path)); assert!(gone(f, &item.file)); }
    assert!(set_aside_files(f).is_empty());
    for path in &paths { assert!(siblings(f, path).is_empty()); }
}

#[test]
fn remove_every_refusal_names_request_and_keeps_later_folders() {
    let e = Every::new(2);
    let f = &e.a.f;
    e.a.trysnaps(2);
    let paths = e.paths();
    let before_refs = refs(f.git);
    write(f, &e.a.request, "kit/zone/untracked", b"unsaved\n");
    let FolderError::MoveRefused { path, paths: untracked } = remove_every(&e).unwrap_err() else { panic!("expected MoveRefused") };
    assert_eq!(path, e.a.request);
    assert_eq!(untracked, vec![PathBuf::from("kit/zone/untracked")]);
    let listed = worktrees(f.git);
    for path in &paths[..2] { assert!(gone(f, path)); assert!(!listed.iter().any(|(p, _)| p == path)); }
    for path in &paths[2..] { assert!(is_folder(f, path)); assert!(listed.iter().any(|(p, _)| p == path)); }
    let mut aside = BTreeSet::new();
    for path in &paths[..2] {
        let found = siblings(f, path);
        assert_eq!(found.len(), 1);
        aside.insert(found[0].clone());
    }
    assert_eq!(aside.len(), 2);
    assert_eq!(set_aside_files(f).len(), 2);
    assert!(siblings(f, &e.a.request).is_empty());
    let swept = folders::sweep_set_aside(f.git, folder_log!(f), &*f.files).unwrap();
    assert_eq!(swept.deleted.into_iter().collect::<BTreeSet<_>>(), aside);
    assert!(swept.left.is_empty());
    for path in &paths { assert!(siblings(f, path).is_empty()); }
    assert!(set_aside_files(f).is_empty());
    for path in &paths[2..] { assert!(is_folder(f, path)); assert!(worktrees(f.git).iter().any(|(p, _)| p == path)); }
    assert_eq!(refs(f.git), before_refs);
}

#[test]
fn remove_every_unreachable_is_preflighted_before_any_removal() {
    let e = Every::new(2);
    let f = &e.a.f;
    let volume = f.files.volume_of(&e.zone).unwrap();
    let record = f.git.git_dir(&e.zone).unwrap().join("wuji-folder.json");
    edit_volume(f, &record, volume, Some(volume.checked_add(1).unwrap()));
    f.files.remove_tree(&e.zone).unwrap();
    let before = e.a.state();
    let error = remove_every(&e).unwrap_err();
    assert!(matches!(error, FolderError::FolderUnreachable { path, why } if path == e.zone && !why.is_empty()));
    assert_eq!(e.a.state(), before);
    for path in &e.paths()[..3] { assert!(is_folder(f, path)); }
}

#[test]
fn remove_every_recovers_an_open_folder_remove_intent() {
    let e = Every::new(2);
    let f = &e.a.f;
    e.a.trysnaps(2);
    let before_refs = refs(f.git);
    let paths = e.paths();
    let killed = &paths[0];
    let op_id = f.log.new_op_id();
    let op = Op {
        key: format!("folders:remove-every:{}@{op_id}", killed.display()), op_id, kind: "folder-remove".into(),
        actor: ACTOR.into(), reason: format!("remove folder {}", killed.display()), at: f.log.unix_now(), moves: vec![],
    };
    let aside = killed.with_file_name(format!(".{}.wuji-set-aside.{KILLED}", killed.file_name().unwrap().to_string_lossy()));
    let record = format!("op_id {}\nkey {}\nfolder {}\nset_aside {}\n", op.op_id, op.key, killed.display(), aside.display());
    f.files.write_whole(&f.common.join("wuji/set-aside").join(KILLED), record.as_bytes()).unwrap();
    f.files.rename(killed, &aside).unwrap();
    f.git.worktree_remove(killed, true).unwrap();
    f.log.set_open_intent(&op, &[]);
    assert!(f.log.open_intent(&op.op_id).unwrap().is_some());
    f.log.recover().unwrap();
    assert!(f.log.open_intent(&op.op_id).unwrap().is_none());
    let (removed, finished) = remove_every(&e).unwrap();
    assert_eq!(removed.iter().map(|(path, _)| path).collect::<Vec<_>>(), paths[1..].iter().collect::<Vec<_>>());
    assert!(folders::finish_set_aside(&*f.files, &finished).is_empty());
    assert!(paths.iter().all(|path| gone(f, path)));
    assert!(worktrees(f.git).iter().all(|(path, _)| !paths.contains(path)));
    assert_eq!(refs(f.git), before_refs);
    let swept = folders::sweep_set_aside(f.git, folder_log!(f), &*f.files).unwrap();
    assert_eq!(swept.deleted, vec![aside]);
    assert!(swept.left.is_empty());
    assert!(set_aside_files(f).is_empty());
    for path in &paths { assert!(siblings(f, path).is_empty()); }
}

#[test]
fn remove_every_leaves_worktrees_without_a_folder_record() {
    let f = Fixture::new();
    let plain = f.top.join("plain");
    f.git.worktree_add(&plain, &f.head, None).unwrap();
    let before = worktrees(f.git);
    assert_eq!(before.len(), 2);
    let (removed, aside) = caller(&f, || folders::remove_every_folder(
        f.git, folder_log!(f), &*f.files, ACTOR, crate::FOLDERS_WAIT)).unwrap();
    assert!(removed.is_empty(), "{removed:?}");
    assert!(aside.is_empty(), "{aside:?}");
    assert_eq!(worktrees(f.git), before);
    assert!(is_folder(&f, &plain));
    assert!(records(&f).is_empty());
}

#[test]
fn remove_every_is_refused_at_a_held_folder_lock_and_keeps_that_folder_and_later_ones() {
    let e = Every::new(2);
    let f = &e.a.f;
    let paths = e.paths();
    let before_refs = refs(f.git);
    let holder = LockRecord { start: None, pid: 42, host: "other-host".into(), key: "every-lock-test".into(), since: 123 };
    f.log.hold_lock(&LockName::Folder("request".into()), holder.clone());
    let error = caller(f, || folders::remove_every_folder(
        f.git, folder_log!(f), &*f.files, ACTOR, crate::NO_WAIT)).unwrap_err();
    assert!(matches!(&error, FolderError::Lock(LockError::Held { holder: actual, .. }) if *actual == holder), "{error:?}");
    let listed = worktrees(f.git);
    for path in &paths[..2] { assert!(gone(f, path)); assert!(!listed.iter().any(|(p, _)| p == path)); }
    for path in &paths[2..] { assert!(is_folder(f, path)); assert!(listed.iter().any(|(p, _)| p == path)); }
    assert!(siblings(f, &e.a.request).is_empty());
    assert_eq!(set_aside_files(f).len(), 2);
    assert_eq!(refs(f.git), before_refs);
}
