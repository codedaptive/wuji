// codechi:test zit
use super::maintenance_support::*;
use crate::support::{folder_log, set_ref, setup, Fixture};
use crate::FOLDERS_WAIT;
use folders::make_request_folder_waiting;
use wuji_types::{FolderError, OpPhase, OpResult, ProtectedRef, SweptRefs};
use std::io::ErrorKind;
use system_memory::Method;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};

fn sweep_folders(f: &Fixture) -> Result<SweptRefs, FolderError> {
    caller(f, || folders::sweep_refs(f.git, folder_log!(f), &*f.files, ACTOR, &[], &[], &[], FOLDERS_WAIT))
}

#[test]
fn sweep_deletes_closed_snapshot_joined_leftover_and_extra_but_keeps_open_unjoined_and_checked_out() {
    let m = Removal::new(); m.snapshot();
    let pending = child(&m.f, "unjoined work");
    for (name, id) in [
        ("refs/heads/req/red/left", &m.f.head), ("refs/wuji/snap/red/left", &m.f.head),
        ("refs/heads/req/red/pending", &pending), ("refs/wuji/snap/red/pending", &pending),
        ("refs/wuji/snap/red/closed", &m.f.head), ("refs/checkpoints/closed", &m.f.head),
    ] { set_ref(m.f.git, name, None, id); }
    let mut expected = refs(m.f.git);
    let deleted = ["refs/wuji/snap/red/closed", "refs/heads/req/red/left", "refs/wuji/snap/red/left", "refs/checkpoints/closed"];
    for name in deleted { expected.remove(name); }
    let start = records(&m.f).len();
    let extra = ["refs/checkpoints/closed".into(), "refs/checkpoints/absent".into(), "refs/checkpoints/closed".into()];
    assert_eq!(sweep(&m.f, m.f.git, &[], &extra, &[]).unwrap(), deleted);
    assert_eq!(refs(m.f.git), expected);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()), "joined but checked-out request is kept");
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), Some(m.f.head.clone()));
    assert_eq!(m.f.git.read_ref("refs/heads/req/red/pending").unwrap(), Some(pending));
    assert_eq!(m.f.files.read(&m.folder.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    let ops = records(&m.f); assert_delete_pair(&ops[start..], "folder-sweep-refs", &deleted, &m.f.head);
    assert!(sweep(&m.f, m.f.git, &[], &["refs/checkpoints/absent".into()], &[]).unwrap().is_empty());
    assert_eq!(records(&m.f), ops, "empty selection logs no op");
    assert_eq!(refs(m.f.git), expected);
}

#[test]
fn sweep_keeps_dropped_ref_until_named_as_extra() {
    let f = Fixture::new();
    let name = "refs/wuji/dropped/red/one/example/branch";
    set_ref(f.git, name, None, &f.head);
    assert!(!sweep(&f, f.git, &[], &[], &[]).unwrap().iter().any(|deleted| deleted == name));
    assert_eq!(f.git.read_ref(name).unwrap(), Some(f.head.clone()));
    assert_eq!(sweep(&f, f.git, &[], &[name.into()], &[]).unwrap(), [name]);
    assert_eq!(f.git.read_ref(name).unwrap(), None);
}

#[test]
fn sweep_names_unreachable_request_and_keeps_its_refs_and_record() {
    let f = Fixture::new();
    let (_, folder) = nested_request(&f);
    let record_file = folders::record::record_path(&f.git.git_dir(&folder).unwrap());
    let record = f.files.read(&record_file).unwrap().unwrap();
    f.files.fail_entry_at(folder.clone(), ErrorKind::PermissionDenied);
    let swept = sweep_folders(&f).unwrap();
    let matches = swept.unreachable.iter().filter(|entry| entry.path == folder).collect::<Vec<_>>();
    assert_eq!(matches.len(), 1);
    assert!(matches[0].why.contains("cannot be read"), "{}", matches[0].why);
    assert!(!swept.deleted.iter().any(|name| name == BRANCH || name == SNAP));
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.read_ref(SNAP).unwrap(), Some(f.head.clone()));
    assert_eq!(f.files.read(&record_file).unwrap().unwrap(), record);
    assert_eq!(f.files.read(&folder.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
}

#[test]
fn sweep_holds_gone_joined_folder_with_differing_snapshot() {
    let m = Removal::new();
    differing_snapshot(&m);
    let listed = worktree(m.f.git, BRANCH).path;
    let branch = m.f.git.read_ref(BRANCH).unwrap();
    let snapshot = m.f.git.read_ref(SNAP).unwrap();
    let before_log = records(&m.f);
    let record = m.git_dir.join("wuji-folder.json");
    let before_record = m.f.files.read(&record).unwrap().unwrap();
    m.f.files.remove_tree(&m.folder).unwrap();
    let swept = sweep_folders(&m.f).unwrap();
    assert_eq!(swept.held, vec![wuji_types::HeldFolder {
        path: listed.clone(), why: "its last snapshot holds work its branch lacks".to_string(),
    }]);
    assert_eq!(swept.held[0].reason(), wuji_types::HeldReason::SnapshotHoldsWork);
    assert!(!swept.deleted.iter().any(|name| name == BRANCH || name == SNAP));
    assert!(swept.gone.is_empty());
    assert_eq!(worktree(m.f.git, BRANCH).path, listed);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), branch);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), snapshot);
    assert_eq!(m.f.files.read(&record).unwrap().unwrap(), before_record);
    assert_eq!(records(&m.f), before_log);
}

#[test]
fn sweep_holds_gone_joined_folder_with_unreadable_snapshot_tree() {
    let m = Removal::new();
    let blob = m.f.git.write_blob(b"not a tree").unwrap();
    set_ref(m.f.git, SNAP, None, &blob);
    let error = m.f.git.tree_of(&blob).unwrap_err().to_string();
    assert!(!error.is_empty());
    let listed = worktree(m.f.git, BRANCH).path;
    let before_refs = refs(m.f.git);
    let before_log = records(&m.f);
    let record = m.git_dir.join("wuji-folder.json");
    let before_record = m.f.files.read(&record).unwrap().unwrap();
    m.f.files.remove_tree(&m.folder).unwrap();
    let swept = sweep_folders(&m.f).unwrap();
    assert_eq!(swept.held.len(), 1);
    assert_eq!(swept.held[0].path, listed);
    assert_eq!(swept.held[0].why, error);
    assert_eq!(swept.held[0].reason(), wuji_types::HeldReason::Unreadable(error));
    assert!(swept.gone.is_empty());
    assert_eq!(refs(m.f.git), before_refs);
    assert_eq!(worktree(m.f.git, BRANCH).path, listed);
    assert_eq!(m.f.files.read(&record).unwrap().unwrap(), before_record);
    assert_eq!(records(&m.f), before_log);
}

#[test]
fn sweep_gone_folder_tears_down_only_when_joined() {
    for joined in [true, false] {
        let m = Removal::new(); m.snapshot();
        let tip = if joined { m.f.head.clone() } else { child(&m.f, "unjoined request") };
        if !joined { set_ref(m.f.git, BRANCH, Some(&m.f.head), &tip); }
        let listed = worktree(m.f.git, BRANCH).path;
        let volume = m.f.files.volume_of(&m.folder).unwrap();
        let start = records(&m.f).len();
        m.f.files.remove_tree(&m.folder).unwrap();
        let swept = sweep_folders(&m.f).unwrap();
        if joined {
            assert_eq!(swept.gone, std::slice::from_ref(&listed));
            assert_eq!(swept.deleted, [BRANCH.to_string(), SNAP.to_string()]);
            assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
            assert_delete_pair(&records(&m.f)[start..], "folder-sweep-refs", &[BRANCH, SNAP], &m.f.head);
            let expected = gone_values(&listed, volume);
            assert_eq!(values_from(&m.f, start), [expected.clone(), expected], "intent and done name the evidence");
        } else {
            assert!(swept.gone.is_empty());
            assert_eq!(worktree(m.f.git, BRANCH).path, listed);
            assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(tip));
        }
    }
}

#[test]
fn sweep_stops_at_the_first_refusing_folder_and_the_next_sweep_finishes() {
    let m = Removal::new(); m.snapshot();
    let second_folder = m.f.top.join("removable-two");
    let third_folder = m.f.top.join("removable-three");
    for (folder, request, snap) in [
        (&second_folder, "two", "refs/wuji/snap/red/two"),
        (&third_folder, "three", "refs/wuji/snap/red/three"),
    ] {
        make_request_folder_waiting(&setup(&m.f, folder), folder_log!(m.f), "red", request, &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        set_ref(m.f.git, snap, None, &m.f.head);
    }
    let selected = [BRANCH, "refs/heads/req/red/three", "refs/heads/req/red/two", SNAP,
        "refs/wuji/snap/red/three", "refs/wuji/snap/red/two"];
    let before_refs = refs(m.f.git);
    let start = records(&m.f).len();
    for folder in [&m.folder, &second_folder, &third_folder] { m.f.files.remove_tree(folder).unwrap(); }
    let entries = m.f.git.worktree_list().unwrap().into_iter()
        .filter(|w| w.branch.as_deref().is_some_and(|branch| selected[..3].contains(&branch)))
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 3);
    let first_lock = entries[0].admin_dir.as_ref().unwrap().join("locked");
    assert!(m.f.files.remove_file(&first_lock).unwrap());
    let locked = entries[1].admin_dir.as_ref().unwrap().join("locked");
    m.f.files.fail_once(Method::RemoveFile, ErrorKind::PermissionDenied.into());
    let error = sweep_folders(&m.f).unwrap_err();
    assert!(matches!(&error, FolderError::Io { path, .. } if *path == locked), "{error:?}");
    let after = m.f.git.worktree_list().unwrap();
    assert!(!after.iter().any(|w| w.path == entries[0].path));
    for entry in &entries[1..] { assert!(after.iter().any(|w| w.path == entry.path)); }
    assert_eq!(m.f.files.read(&entries[2].admin_dir.as_ref().unwrap().join("locked")).unwrap().unwrap(), b"ccwuji folder\n");
    assert_eq!(refs(m.f.git), before_refs);
    let ops = records(&m.f);
    assert_eq!(ops.len(), start + 2);
    assert_eq!(ops[start].phase, OpPhase::Intent);
    assert_eq!(ops[start + 1].phase, OpPhase::Failed);
    assert_eq!(ops[start].op_id, ops[start + 1].op_id);
    assert!(matches!(&ops[start + 1].result, Some(OpResult::StepRefused { why }) if why.contains("locked")));

    assert_eq!(m.f.files.read(&locked).unwrap().unwrap(), b"ccwuji folder\n", "the refused folder keeps its lock file");
    let swept = sweep_folders(&m.f).unwrap();
    assert_eq!(swept.gone, [entries[1].path.clone(), entries[2].path.clone()]);
    let mut deleted = swept.deleted;
    deleted.sort();
    assert_eq!(deleted, selected);
    let mut expected_refs = before_refs;
    for name in selected { expected_refs.remove(name); }
    assert_eq!(refs(m.f.git), expected_refs);
    let after = m.f.git.worktree_list().unwrap();
    assert!(entries.iter().all(|entry| after.iter().all(|w| w.path != entry.path)));
}

#[test]
fn sweep_names_gone_folder_on_another_recorded_volume_without_touching_it() {
    let m = Removal::new(); m.snapshot();
    let volume = m.f.files.volume_of(&m.folder).unwrap();
    let record = m.git_dir.join("wuji-folder.json");
    edit_volume(&m.f, &record, volume, Some(volume.checked_add(1).unwrap()));
    let before_record = m.f.files.read(&record).unwrap().unwrap();
    let before_refs = refs(m.f.git);
    let listed = worktree(m.f.git, BRANCH).path;
    m.f.files.remove_tree(&m.folder).unwrap();
    let swept = sweep_folders(&m.f).unwrap();
    assert!(swept.unreachable.iter().any(|entry| entry.path == listed && !entry.why.is_empty()));
    assert!(!swept.gone.contains(&listed));
    assert_eq!(worktree(m.f.git, BRANCH).path, listed);
    assert_eq!(refs(m.f.git), before_refs);
    assert_eq!(m.f.files.read(&record).unwrap().unwrap(), before_record);
}

#[test]
fn forbidden_namespace_and_caller_protected_extras_refuse_before_any_op_or_deletion_even_when_absent() {
    for name in ["refs/heads/keep", "refs/wuji/keep", "refs/remotes/origin/keep", "refs/checkpoints/protected"] {
        for present in [false, true] {
            let m = Removal::new();
            for candidate in ["refs/wuji/snap/red/closed", "refs/checkpoints/allowed"] {
                set_ref(m.f.git, candidate, None, &m.f.head);
            }
            if present { set_ref(m.f.git, name, None, &m.f.head); }
            let before_refs = refs(m.f.git);
            let before_log = records(&m.f);
            let protected = [ProtectedRef { refname: "refs/checkpoints/protected".into(), by: "fixture-owner".into() }];
            let extra = ["refs/checkpoints/allowed".into(), name.into()];
            let error = sweep(&m.f, m.f.git, &[], &extra, &protected).unwrap_err();
            let FolderError::ExtraRefRefused { refname, reason } = error else {
                panic!("expected ExtraRefRefused: {error:?}");
            };
            assert_eq!(refname, name);
            if name == "refs/checkpoints/protected" { assert_eq!(reason, "is protected by fixture-owner"); }
            else { assert!(reason.starts_with("is under refs/"), "{reason}"); }
            assert_eq!(refs(m.f.git), before_refs, "present={present} {name}");
            assert_eq!(records(&m.f), before_log);
        }
    }
}
