// codechi:test zit
use git_memory::GitMemory;
use land::publish_hotfix_recorded;
use oplog_memory::LogMemory;
use system_memory::Memory;
use std::path::Path;
use std::sync::Arc;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRemote, LogOps};
use wuji_types::{
    HotfixJudged, LandRefs, LockError,
    LockName, LockRecord, Op, OplogError, PublishError, PublishRecordedError, PushLease, PushRef, RefMove, RefUpdate,
};

fn guarded(case: &str) {
    let files = Arc::new(Memory::new());
    files.create_dir_all(Path::new("/repo")).unwrap();
    files.create_dir_all(Path::new("/origin")).unwrap();
    let git = if case == "checked-out" { GitMemory::new("/repo").with_files(files.clone()) } else { GitMemory::new("/repo") };
    let origin = if case == "checked-out" { GitMemory::new("/origin").with_files(files) } else { GitMemory::new("/origin") };
    git.add_remote("origin", &origin);
    let log = LogMemory::new(&git);
    let origin_log = LogMemory::new(&origin);
    let fs = Memory::new();
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let hotfix = git.commit_tree(&tree, &[base.clone()], "hotfix", None, None).unwrap();
    git.update_refs(&["refs/heads/main", "refs/heads/integration"].map(|name| RefUpdate { refname: name.into(), old: None, new: base.clone() })).unwrap();
    git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(base.clone()), lease: PushLease::Absent }], None, true).unwrap();
    git.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: base.clone() }]).unwrap();
    git.put_on_branch(Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
    origin.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: base.clone() }]).unwrap();
    origin.put_on_branch(Path::new("/origin"), "refs/heads/wuji-top", None).unwrap();
    if case == "incoming" {
        git.push_labelled("origin", &[
            PushRef { refname: format!("refs/wuji/incoming/{hotfix}/commit"), new: Some(hotfix.clone()), lease: PushLease::Absent },
        ], None, true).unwrap();
    }
    if case == "held-repeat" {
        let op = Op { op_id: "open-hotfix".into(), key: format!("publish-push:origin:refs/heads/main:{base}:{hotfix}"), kind: "publish-push".into(), actor: "zit@host".into(), reason: "interrupted hotfix push".into(), at: 1, moves: vec![RefMove { refname: "refs/heads/main".into(), old: Some(base.clone()), new: hotfix.clone() }] };
        log.open_remote_intent(&op, "origin").unwrap();
    }
    let holder = LockRecord { pid: 7, host: "other".into(), key: "held".into(), since: 1, start: None };
    if case.starts_with("held") { origin_log.hold_lock(&LockName::Land, holder.clone()); }
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let checkout = Path::new("/origin/linked");
    if case == "checked-out" {
        origin.worktree_add(checkout, &base, None).unwrap();
        origin.put_on_branch(checkout, "refs/heads/main", None).unwrap();
    }
    let before = log.read_op_log().unwrap().records;
    let branches = ["refs/heads/main", "refs/heads/integration"];
    let local_before = branches.map(|name| git.read_ref(name).unwrap());
    let origin_before = branches.map(|name| origin.read_ref(name).unwrap());
    let answer = publish_hotfix_recorded(&git, &log, Some((&origin, &origin_log)), &fs, &refs, "zit@host", true, false, &hotfix);
    if case == "checked-out" {
        assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::CheckedOut { branch, paths })) if branch == "main" && paths == vec![checkout.to_path_buf()]));
        assert_eq!(log.read_op_log().unwrap().records, before);
        assert_eq!(branches.map(|name| git.read_ref(name).unwrap()), local_before);
        assert_eq!(branches.map(|name| origin.read_ref(name).unwrap()), origin_before);
        assert!(origin_log.read_op_log().unwrap().records.is_empty());
        assert!(origin.list_refs("refs/wuji/evidence/").unwrap().is_empty());
    } else if case.starts_with("held") {
        assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::Oplog(OplogError::Lock(LockError::Held { holder: found, .. })))) if found == holder));
        if case == "held-repeat" { assert!(log.open_intent("open-hotfix").unwrap().is_some()); }
        else { assert!(log.read_op_log().unwrap().records.iter().all(|r| r.kind != "publish-push")); }
    } else {
        assert_eq!(answer.unwrap(), HotfixJudged::Published { origin: hotfix.clone(), integration_followed: true, pushed: true });
        let records = origin_log.read_op_log().unwrap().records;
        assert_eq!(records.iter().filter(|r| r.kind == "publish-hotfix-received" && r.phase == wuji_types::OpPhase::Done).count(), 1);
        assert_eq!(records.iter().filter(|r| r.kind == "incoming-cleared" && r.phase == wuji_types::OpPhase::Done).count(), 1);
    }
    let expected = if case == "published" || case == "incoming" { hotfix } else { base };
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(expected.clone()));
    assert_eq!(origin.read_ref("refs/heads/main").unwrap(), Some(expected));
    assert!(origin.list_refs("refs/wuji/incoming/").unwrap().is_empty());
}

#[test]
fn guarded_origin_moved_is_taken_in() {
    let git = GitMemory::new("/repo");
    let origin = GitMemory::new("/origin");
    git.add_remote("origin", &origin);
    let log = LogMemory::new(&git);
    let origin_log = LogMemory::new(&origin);
    let fs = Memory::new();
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    let hotfix = git.commit_tree(&tree, &[base.clone()], "hotfix", None, None).unwrap();
    let found = git.commit_tree(&tree, &[base.clone()], "other", None, None).unwrap();
    git.update_refs(&["refs/heads/main", "refs/heads/integration"].map(|name| RefUpdate { refname: name.into(), old: None, new: base.clone() })).unwrap();
    git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(found.clone()), lease: PushLease::Absent }], None, true).unwrap();
    git.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: base.clone() }]).unwrap();
    git.put_on_branch(Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
    origin.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: base.clone() }]).unwrap();
    origin.put_on_branch(Path::new("/origin"), "refs/heads/wuji-top", None).unwrap();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    assert_eq!(publish_hotfix_recorded(&git, &log, Some((&origin, &origin_log)), &fs, &refs, "zit@host", true, false, &hotfix).unwrap(), HotfixJudged::OriginMoved { found: found.clone() });
    assert_eq!(origin.read_ref("refs/heads/main").unwrap(), Some(found.clone()));
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(found));
    assert!(origin.list_refs("refs/wuji/incoming/").unwrap().is_empty());
}

#[test]
fn checked_out_hotfix_guarded_origin() { guarded("checked-out"); }
#[test]
fn published_into_guarded_origin() { guarded("published"); }
#[test]
fn guarded_origin_finishes_after_incoming_push() { guarded("incoming"); }
#[test]
fn held_origin_land_lock_leaves_nothing_open() { guarded("held"); }
#[test]
fn held_origin_land_lock_on_a_repeat_leaves_the_intent_open() { guarded("held-repeat"); }
