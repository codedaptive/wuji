// codechi:test rit
//! sweep_refs joins real branch containment/worktree discovery, oplog and maintenance. Each sweep runs in a test
//! child (the `*_shimmed_child` tests) with instrument's git shim first on its PATH; the parent checks the state after.
//! A differing snapshot, readable or non-UTF-8, is held; a snapshot tree git cannot read is held with gitio's error.
//! In both cases the gone joined folder's refs and worktree entry remain intact.
use super::maintenance_support::*;
use crate::support::{assert_child_passed, run, setup};
use folders::{make_request_folder_waiting, FolderError};
use crate::FOLDERS_WAIT;
use gitio::Oid;
use oplog::ProtectedRef;
use std::fs;
use std::path::Path;

/// In a child: sweep_refs under the caller's lock, no zones, the extra refs the parent set in WUJI_TEST_EXTRA.
fn sweep_in_child(protected: &[ProtectedRef]) -> Result<Vec<String>, FolderError> {
    let (git, common) = worker_git();
    let extra = words("WUJI_TEST_EXTRA");
    caller(&git, &common, || folders::sweep_refs(&git, ACTOR, &[], &extra, protected, &oplog::KillPidProbe, FOLDERS_WAIT)).map(|swept| swept.deleted)
}
fn words(name: &str) -> Vec<String> { given(name).split_whitespace().map(str::to_string).collect() }
/// How many git calls in instrument's verbs log had `verb` as their verb.
fn calls(verbs: &Path, verb: &str) -> usize { fs::read_to_string(verbs).unwrap().lines().filter(|line| *line == verb).count() }

#[test]
fn sweep_deletes_closed_snapshot_joined_leftover_and_extra_but_keeps_open_unjoined_and_checked_out() {
    let m = Removal::new(); m.snapshot();
    let pending = child(&m.f, "unjoined work");
    for (name, id) in [
        ("refs/heads/req/red/left", &m.f.head), ("refs/wuji/snap/red/left", &m.f.head),
        ("refs/heads/req/red/pending", &pending), ("refs/wuji/snap/red/pending", &pending),
        ("refs/wuji/snap/red/closed", &m.f.head), ("refs/checkpoints/closed", &m.f.head),
    ] { run(&m.f.git, &["update-ref", name, id.as_str()]); }
    let mut expected = refs(&m.f.git);
    let deleted = ["refs/wuji/snap/red/closed", "refs/heads/req/red/left", "refs/wuji/snap/red/left", "refs/checkpoints/closed"];
    for name in deleted { expected.remove(name); }
    let start = records(&m.f).len();
    let (mut child, _, verbs) = instrument(&m.f, "observe", "", &m.f.head, "sweeps::sweep_deletes_shimmed_child");
    child.env("WUJI_TEST_EXTRA", "refs/checkpoints/closed refs/checkpoints/absent refs/checkpoints/closed").env("WUJI_TEST_DELETED", deleted.join(" "));
    assert_child_passed(&child.output().unwrap());
    assert_eq!(refs(&m.f.git), expected);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()), "joined but checked-out request is kept");
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), Some(m.f.head.clone()));
    assert_eq!(m.f.git.read_ref("refs/heads/req/red/pending").unwrap(), Some(pending));
    assert_eq!(fs::read(m.folder.join("kit/zone/file")).unwrap(), b"zone\n");
    let ops = records(&m.f); assert_delete_pair(&ops[start..], "folder-sweep-refs", &deleted, &m.f.head);
    assert_eq!(calls(&verbs, "maintenance"), 1);
    let before_log = log(&m.f);
    child.env("WUJI_TEST_EXTRA", "refs/checkpoints/absent").env("WUJI_TEST_DELETED", "");
    assert_child_passed(&child.output().unwrap());
    assert_eq!(log(&m.f), before_log, "empty selection logs no op");
    assert_eq!(calls(&verbs, "maintenance"), 2, "maintenance still runs with no refs to sweep");
    assert_eq!(refs(&m.f.git), expected);
}

#[test]
#[ignore = "runs only as the shimmed child of sweep_deletes_closed_snapshot_joined_leftover_and_extra_but_keeps_open_unjoined_and_checked_out"]
fn sweep_deletes_shimmed_child() {
    assert_eq!(sweep_in_child(&[]).unwrap(), words("WUJI_TEST_DELETED"));
}

#[test]
fn sweep_keeps_dropped_ref_until_named_as_extra() {
    let f = crate::support::Fixture::new();
    let name = "refs/wuji/dropped/red/one/example/branch";
    run(&f.git, &["update-ref", name, f.head.as_str()]);
    let swept = caller(&f.git, &f.common, || folders::sweep_refs(&f.git, ACTOR, &[], &[], &[], &oplog::KillPidProbe, FOLDERS_WAIT)).unwrap();
    assert!(!swept.deleted.iter().any(|deleted| deleted == name));
    assert_eq!(f.git.read_ref(name).unwrap(), Some(f.head.clone()));
    let swept = caller(&f.git, &f.common, || folders::sweep_refs(&f.git, ACTOR, &[], &[name.into()], &[], &oplog::KillPidProbe, FOLDERS_WAIT));
    assert!(swept.is_ok(), "named dropped ref must be accepted: {swept:?}");
    assert_eq!(swept.unwrap().deleted, [name.to_string()]);
    assert_eq!(f.git.read_ref(name).unwrap(), None);
}

#[test]
fn sweep_names_unreachable_request_and_keeps_its_refs_and_record() {
    let f = crate::support::Fixture::new();
    let (parent, folder) = nested_request(&f);
    let listed_path = fs::canonicalize(&folder).unwrap();
    let record_file = folders::record::record_path(&f.git.git_dir(&folder).unwrap());
    let record = fs::read(&record_file).unwrap();
    let guard = DenyAccess::new(&parent);
    assert_eq!(fs::symlink_metadata(&folder).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let swept = caller(&f.git, &f.common, || folders::sweep_refs(&f.git, ACTOR, &[], &[], &[], &oplog::KillPidProbe, FOLDERS_WAIT)).unwrap();
    drop(guard);
    let matches = swept.unreachable.iter().filter(|entry| fs::canonicalize(&entry.path).unwrap() == listed_path).collect::<Vec<_>>();
    assert_eq!(matches.len(), 1);
    assert!(matches[0].why.contains("cannot be read"), "{}", matches[0].why);
    assert!(!swept.deleted.iter().any(|name| name == BRANCH || name == SNAP));
    assert_eq!(f.git.read_ref(BRANCH).unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.read_ref(SNAP).unwrap(), Some(f.head.clone()));
    assert_eq!(fs::read(record_file).unwrap(), record);
    assert_eq!(fs::read(folder.join("kit/zone/file")).unwrap(), b"zone\n");
}

#[cfg(unix)]
#[test]
fn sweep_holds_gone_joined_folder_with_differing_snapshot() {
    let m = Removal::new();
    differing_snapshot(&m);
    let listed = worktree(&m.f.git, BRANCH).path;
    let branch = m.f.git.read_ref(BRANCH).unwrap();
    let snapshot = m.f.git.read_ref(SNAP).unwrap();
    let before_log = log(&m.f);
    let record = m.git_dir.join("wuji-folder.json");
    let before_record = fs::read(&record).unwrap();
    fs::remove_dir_all(&m.folder).unwrap();
    let swept = caller(&m.f.git, &m.f.common, || folders::sweep_refs(&m.f.git, ACTOR, &[], &[], &[], &oplog::KillPidProbe, FOLDERS_WAIT)).unwrap();
    assert_eq!(swept.held, vec![folders::HeldFolder {
        path: listed.clone(), why: "its last snapshot holds work its branch lacks".to_string(),
    }]);
    assert_eq!(swept.held[0].reason(), folders::HeldReason::SnapshotHoldsWork);
    assert!(!swept.deleted.iter().any(|name| name == BRANCH || name == SNAP));
    assert!(swept.gone.is_empty());
    assert_eq!(worktree(&m.f.git, BRANCH).path, listed);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), branch);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), snapshot);
    assert_eq!(fs::read(record).unwrap(), before_record);
    assert_eq!(log(&m.f), before_log);
}

#[cfg(unix)]
#[test]
fn sweep_holds_gone_joined_folder_with_non_utf8_snapshot() {
    let m = Removal::new();
    let tree = String::from_utf8(run(&m.f.git, &["rev-parse", "HEAD:kit"])).unwrap();
    let commit = non_utf8_commit(&m, &tree);
    assert!(m.f.git.commit_info(&commit).is_err());
    run(&m.f.git, &["update-ref", SNAP, commit.as_str()]);
    let listed = worktree(&m.f.git, BRANCH).path;
    let branch = m.f.git.read_ref(BRANCH).unwrap();
    let snapshot = m.f.git.read_ref(SNAP).unwrap();
    let before_log = log(&m.f);
    let record = m.git_dir.join("wuji-folder.json");
    let before_record = fs::read(&record).unwrap();
    fs::remove_dir_all(&m.folder).unwrap();
    let swept = caller(&m.f.git, &m.f.common, || folders::sweep_refs(&m.f.git, ACTOR, &[], &[], &[], &oplog::KillPidProbe, FOLDERS_WAIT)).unwrap();
    assert_eq!(swept.held, vec![folders::HeldFolder {
        path: listed.clone(), why: "its last snapshot holds work its branch lacks".to_string(),
    }]);
    assert_eq!(swept.held[0].reason(), folders::HeldReason::SnapshotHoldsWork);
    assert!(!swept.deleted.iter().any(|name| name == BRANCH || name == SNAP));
    assert!(swept.gone.is_empty());
    assert_eq!(worktree(&m.f.git, BRANCH).path, listed);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), branch);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), snapshot);
    assert_eq!(fs::read(record).unwrap(), before_record);
    assert_eq!(log(&m.f), before_log);
}

#[cfg(unix)]
#[test]
fn sweep_holds_gone_joined_folder_with_unreadable_snapshot_tree() {
    let m = Removal::new();
    let output = testkit::raw_git(&m.f.git.repo, &["hash-object", "-w", "--stdin"], &testkit::RawGitOpts {
        stdin: Some(b"not a tree".to_vec()), ..Default::default()
    });
    let blob = Oid::parse(String::from_utf8(output.stdout).unwrap().trim()).unwrap();
    run(&m.f.git, &["update-ref", SNAP, blob.as_str()]);
    let error = m.f.git.tree_of(&blob).unwrap_err().to_string();
    assert!(!error.is_empty());
    let listed = worktree(&m.f.git, BRANCH).path;
    let before_refs = refs(&m.f.git);
    let before_log = log(&m.f);
    let record = m.git_dir.join("wuji-folder.json");
    let before_record = fs::read(&record).unwrap();
    fs::remove_dir_all(&m.folder).unwrap();
    let swept = caller(&m.f.git, &m.f.common, || folders::sweep_refs(&m.f.git, ACTOR, &[], &[], &[], &oplog::KillPidProbe, FOLDERS_WAIT)).unwrap();
    assert_eq!(swept.held.len(), 1);
    assert_eq!(swept.held[0].path, listed);
    assert_eq!(swept.held[0].why, error);
    assert_eq!(swept.held[0].reason(), folders::HeldReason::Unreadable(error));
    assert!(swept.gone.is_empty());
    assert_eq!(refs(&m.f.git), before_refs);
    assert_eq!(worktree(&m.f.git, BRANCH).path, listed);
    assert_eq!(fs::read(record).unwrap(), before_record);
    assert_eq!(log(&m.f), before_log);
}

#[test]
fn sweep_gone_folder_tears_down_only_when_joined() {
    for joined in [true, false] {
        let m = Removal::new(); m.snapshot();
        let tip = if joined { m.f.head.clone() } else { child(&m.f, "unjoined request") };
        if !joined { run(&m.f.git, &["update-ref", BRANCH, tip.as_str()]); }
        let listed = worktree(&m.f.git, BRANCH).path;
        let volume = std::os::unix::fs::MetadataExt::dev(&fs::symlink_metadata(&m.folder).unwrap());
        let start = records(&m.f).len();
        fs::remove_dir_all(&m.folder).unwrap();
        let swept = caller(&m.f.git, &m.f.common, || folders::sweep_refs(&m.f.git, ACTOR, &[], &[], &[], &oplog::KillPidProbe, FOLDERS_WAIT)).unwrap();
        if joined {
            assert_eq!(swept.gone, std::slice::from_ref(&listed));
            assert_eq!(swept.deleted, [BRANCH.to_string(), SNAP.to_string()]);
            assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
            assert_delete_pair(&records(&m.f)[start..], "folder-sweep-refs", &[BRANCH, SNAP], &m.f.head);
            let expected = gone_values(&listed, volume);
            assert_eq!(values_from(&m.f, start), [expected.clone(), expected], "intent and done name the evidence");
        } else {
            assert!(swept.gone.is_empty());
            assert_eq!(worktree(&m.f.git, BRANCH).path, listed);
            assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(tip));
        }
    }
}

#[test]
fn sweep_stops_at_the_first_refusing_folder_and_the_next_sweep_finishes() {
    let m = Removal::new(); m.snapshot();
    let second_folder = m.f.repo.path.join("removable-two");
    let third_folder = m.f.repo.path.join("removable-three");
    for (folder, request, snap) in [
        (&second_folder, "two", "refs/wuji/snap/red/two"),
        (&third_folder, "three", "refs/wuji/snap/red/three"),
    ] {
        make_request_folder_waiting(&setup(&m.f.git, folder), "red", request, &["kit/zone".into()], FOLDERS_WAIT).unwrap();
        run(&m.f.git, &["update-ref", snap, m.f.head.as_str()]);
    }
    let selected = [BRANCH, "refs/heads/req/red/three", "refs/heads/req/red/two", SNAP,
        "refs/wuji/snap/red/three", "refs/wuji/snap/red/two"];
    let before_refs = refs(&m.f.git);
    let start = records(&m.f).len();
    for folder in [&m.folder, &second_folder, &third_folder] { fs::remove_dir_all(folder).unwrap(); }
    let entries = m.f.git.worktree_list().unwrap().into_iter()
        .filter(|w| w.branch.as_deref().is_some_and(|branch| selected[..3].contains(&branch)))
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 3);
    // The step tears down in git's list order. The middle folder's admin folder is made read-only: git still lists
    // it, but its lock file cannot be deleted, so the step refuses there (Io naming the lock file).
    let admin = entries[1].admin_dir.clone().unwrap();
    let locked = admin.join("locked");
    let read_only = |mode| fs::set_permissions(&admin, std::os::unix::fs::PermissionsExt::from_mode(mode)).unwrap();
    read_only(0o555);
    let error = caller(&m.f.git, &m.f.common, || folders::sweep_refs(&m.f.git, ACTOR, &[], &[], &[], &oplog::KillPidProbe, FOLDERS_WAIT));
    read_only(0o755);
    let error = error.unwrap_err();
    assert!(matches!(&error, FolderError::Io { path, .. } if *path == locked), "{error:?}");
    let after = m.f.git.worktree_list().unwrap();
    assert!(!after.iter().any(|w| w.path == entries[0].path));
    for entry in &entries[1..] { assert!(after.iter().any(|w| w.path == entry.path)); }
    assert_eq!(fs::read(entries[2].admin_dir.as_ref().unwrap().join("locked")).unwrap(), b"ccwuji folder\n");
    assert_eq!(refs(&m.f.git), before_refs);
    let ops = records(&m.f);
    assert_eq!(ops.len(), start + 2);
    assert_eq!(ops[start].phase, oplog::OpPhase::Intent);
    assert_eq!(ops[start + 1].phase, oplog::OpPhase::Failed);
    assert_eq!(ops[start].op_id, ops[start + 1].op_id);
    assert!(matches!(&ops[start + 1].result, Some(oplog::OpResult::StepRefused { why }) if why.contains("locked")));

    assert_eq!(fs::read(&locked).unwrap(), b"ccwuji folder\n", "the refused folder keeps its lock file");
    let swept = caller(&m.f.git, &m.f.common, || folders::sweep_refs(&m.f.git, ACTOR, &[], &[], &[], &oplog::KillPidProbe, FOLDERS_WAIT)).unwrap();
    assert_eq!(swept.gone, [entries[1].path.clone(), entries[2].path.clone()]);
    let mut deleted = swept.deleted;
    deleted.sort();
    assert_eq!(deleted, selected);
    let mut expected_refs = before_refs;
    for name in selected { expected_refs.remove(name); }
    assert_eq!(refs(&m.f.git), expected_refs);
    let after = m.f.git.worktree_list().unwrap();
    assert!(entries.iter().all(|entry| after.iter().all(|w| w.path != entry.path)));
}

#[cfg(unix)]
#[test]
fn sweep_names_gone_folder_on_another_recorded_volume_without_touching_it() {
    use std::os::unix::fs::MetadataExt;
    let m = Removal::new(); m.snapshot();
    let volume = fs::symlink_metadata(&m.folder).unwrap().dev();
    let record = m.git_dir.join("wuji-folder.json");
    edit_volume(&record, volume, Some(volume.checked_add(1).unwrap()));
    let before_record = fs::read(&record).unwrap();
    let before_refs = refs(&m.f.git);
    let listed = worktree(&m.f.git, BRANCH).path;
    fs::remove_dir_all(&m.folder).unwrap();
    let swept = caller(&m.f.git, &m.f.common, || folders::sweep_refs(&m.f.git, ACTOR, &[], &[], &[], &oplog::KillPidProbe, FOLDERS_WAIT)).unwrap();
    assert!(swept.unreachable.iter().any(|entry| entry.path == listed && !entry.why.is_empty()));
    assert!(!swept.gone.contains(&listed));
    assert_eq!(worktree(&m.f.git, BRANCH).path, listed);
    assert_eq!(refs(&m.f.git), before_refs);
    assert_eq!(fs::read(record).unwrap(), before_record);
}

#[test]
fn forbidden_namespace_and_caller_protected_extras_refuse_before_any_op_or_deletion_even_when_absent() {
    for name in ["refs/heads/keep", "refs/wuji/keep", "refs/remotes/origin/keep", "refs/checkpoints/protected"] {
        for present in [false, true] {
            let m = Removal::new();
            for candidate in ["refs/wuji/snap/red/closed", "refs/checkpoints/allowed"] {
                run(&m.f.git, &["update-ref", candidate, m.f.head.as_str()]);
            }
            if present { run(&m.f.git, &["update-ref", name, m.f.head.as_str()]); }
            let before_refs = refs(&m.f.git); let before_log = log(&m.f);
            let (mut child, _, verbs) = instrument(&m.f, "observe", "", &m.f.head, "sweeps::sweep_refused_shimmed_child");
            let output = child.env("WUJI_TEST_EXTRA", format!("refs/checkpoints/allowed {name}")).env("WUJI_TEST_REFUSED", name).output().unwrap();
            assert_child_passed(&output);
            assert_eq!(refs(&m.f.git), before_refs, "present={present} {name}");
            assert_eq!(log(&m.f), before_log);
            assert!(calls(&verbs, "for-each-ref") > 0 && calls(&verbs, "worktree") > 0, "the sweep read refs and worktrees");
            assert_eq!(calls(&verbs, "maintenance"), 0, "refusal must precede maintenance too");
        }
    }
}

#[test]
#[ignore = "runs only as the shimmed child of forbidden_namespace_and_caller_protected_extras_refuse_before_any_op_or_deletion_even_when_absent"]
fn sweep_refused_shimmed_child() {
    let name = given("WUJI_TEST_REFUSED");
    let protected = [ProtectedRef { refname: "refs/checkpoints/protected".into(), by: "fixture-owner".into() }];
    match sweep_in_child(&protected).unwrap_err() {
        FolderError::ExtraRefRefused { refname, reason } => {
            assert_eq!(refname, name);
            if name == "refs/checkpoints/protected" { assert_eq!(reason, "is protected by fixture-owner"); }
            else { assert!(reason.starts_with("is under refs/"), "{reason}"); }
        }
        other => panic!("expected ExtraRefRefused: {other:?}"),
    }
}

#[test]
fn sweep_cas_race_names_changed_ref_and_deletes_none_of_the_other_selected_refs() {
    let m = Removal::new();
    let closed = "refs/wuji/snap/red/closed";
    let extra = "refs/checkpoints/closed";
    for name in [closed, extra] { run(&m.f.git, &["update-ref", name, m.f.head.as_str()]); }
    let next = child(&m.f, "concurrent extra ref");
    let mut expected = refs(&m.f.git); expected.insert(extra.into(), next.to_string());
    let (mut child, marker, verbs) = instrument(&m.f, "sweep-race", extra, &next, "sweeps::sweep_race_shimmed_child");
    assert_child_passed(&child.env("WUJI_TEST_EXTRA", extra).output().unwrap());
    assert_eq!(fs::read(marker).unwrap(), b"raced\n");
    assert_eq!(refs(&m.f.git), expected, "transaction must not delete the closed snapshot either");
    assert_eq!(calls(&verbs, "maintenance"), 0);
    assert!(matches!(&records(&m.f).last().unwrap().result, Some(oplog::OpResult::Stale { refname, actual: Some(_) }) if refname == extra));
}

#[test]
#[ignore = "runs only as the shimmed child of sweep_cas_race_names_changed_ref_and_deletes_none_of_the_other_selected_refs"]
fn sweep_race_shimmed_child() {
    let (extra, next) = (given("WUJI_TEST_REF"), Oid::parse(&given("WUJI_TEST_NEW")).unwrap());
    assert!(matches!(sweep_in_child(&[]).unwrap_err(), FolderError::RefMoved { refname, at } if refname == extra && at == Some(next)));
}
