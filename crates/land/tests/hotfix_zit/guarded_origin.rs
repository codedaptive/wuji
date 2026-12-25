// codechi:test zit
use git_memory::GitMemory;
use land::{publish_hotfix_recorded, record_evidence};
use oplog_memory::LogMemory;
use system_memory::Memory;
use std::path::Path;
use std::sync::Arc;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{
    CheckedPublish, EvidenceRule, HotfixJudged, HotfixOutcome, HotfixRefusal, HotfixRule, LandRefs, LockError,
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
    record_evidence(&git, &log, "hotfix-proof", &hotfix, "zit@host", "", None).unwrap();
    if case == "incoming" {
        let evidence = git.read_ref(&format!("refs/wuji/evidence/{hotfix}/hotfix-proof")).unwrap().unwrap();
        git.push_labelled("origin", &[
            PushRef { refname: format!("refs/wuji/incoming/{hotfix}/commit"), new: Some(hotfix.clone()), lease: PushLease::Absent },
            PushRef { refname: format!("refs/wuji/incoming/{hotfix}/evidence/hotfix-proof"), new: Some(evidence), lease: PushLease::Absent },
        ], None, true).unwrap();
    }
    let config = if case == "missing-rule" { "{}" } else if case == "missing-proof" { r#"{"evidence":{"land":[],"publish":["publish-proof"]}}"# } else { r#"{"evidence":{"land":[],"publish":["publish-proof"],"hotfix":["hotfix-proof"]}}"# };
    fs.write_whole(&origin.common_dir().unwrap().join("wuji/config.json"), config.as_bytes()).unwrap();
    if case == "held-repeat" {
        let op = Op { op_id: "open-hotfix".into(), key: format!("publish-push:origin:refs/heads/main:{base}:{hotfix}"), kind: "publish-push".into(), actor: "zit@host".into(), reason: "interrupted hotfix push".into(), at: 1, moves: vec![RefMove { refname: "refs/heads/main".into(), old: Some(base.clone()), new: hotfix.clone() }] };
        log.open_remote_intent(&op, "origin").unwrap();
    }
    let holder = LockRecord { pid: 7, host: "other".into(), key: "held".into(), since: 1, start: None };
    if case.starts_with("held") { origin_log.hold_lock(&LockName::Land, holder.clone()); }
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let rule = EvidenceRule { land: vec![], publish: vec![] };
    let hotfix_rule = HotfixRule { names: vec!["hotfix-proof".into()] };
    let checkout = Path::new("/origin/linked");
    if case == "checked-out" {
        origin.worktree_add(checkout, &base, None).unwrap();
        origin.put_on_branch(checkout, "refs/heads/main", None).unwrap();
    }
    let before = log.read_op_log().unwrap().records;
    let branches = ["refs/heads/main", "refs/heads/integration"];
    let local_before = branches.map(|name| git.read_ref(name).unwrap());
    let origin_before = branches.map(|name| origin.read_ref(name).unwrap());
    let answer = publish_hotfix_recorded(&git, &log, Some((&origin, &origin_log)), &fs, &refs, "zit@host", true, false, Some(&rule), Some(&hotfix_rule), &hotfix);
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
    } else if case != "published" && case != "incoming" {
        let why = if case == "missing-rule" { "the origin has no evidence rule" } else { "the origin's rule lacks publish-proof" };
        assert!(matches!(answer.unwrap(), HotfixJudged::PushRefused { refname, refusal: HotfixRefusal::Guard(text) } if refname == "refs/heads/main" && text == why));
        assert!(origin.list_refs("refs/wuji/evidence/").unwrap().is_empty());
        assert!(origin.list_refs("refs/wuji/incoming/").unwrap().is_empty());
        assert!(origin_log.read_op_log().unwrap().records.is_empty());
        assert_eq!(log.read_op_log().unwrap().records, before);
    } else {
        assert_eq!(answer.unwrap(), HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: hotfix.clone(), integration_followed: true, pushed: true })));
        let name = format!("refs/wuji/evidence/{hotfix}/hotfix-proof");
        let evidence = git.read_ref(&name).unwrap().unwrap();
        assert_eq!(origin.read_ref(&name).unwrap(), Some(evidence.clone()));
        let records = origin_log.read_op_log().unwrap().records;
        assert_eq!(records.iter().filter(|r| r.kind == "evidence-fetched" && r.phase == wuji_types::OpPhase::Done && r.moves == vec![RefMove { refname: name.clone(), old: None, new: evidence.clone() }]).count(), 1);
        assert_eq!(records.iter().filter(|r| r.kind == "publish-hotfix-received" && r.phase == wuji_types::OpPhase::Done).count(), 1);
        assert_eq!(records.iter().filter(|r| r.kind == "incoming-cleared" && r.phase == wuji_types::OpPhase::Done).count(), 1);
    }
    let expected = if case == "published" || case == "incoming" { hotfix } else { base };
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(expected.clone()));
    assert_eq!(origin.read_ref("refs/heads/main").unwrap(), Some(expected));
    assert!(origin.list_refs("refs/wuji/incoming/").unwrap().is_empty());
}

#[test]
fn guarded_origin_moved_with_evidence_is_taken_in() {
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
    record_evidence(&git, &log, "hotfix-proof", &hotfix, "zit@host", "", None).unwrap();
    record_evidence(&origin, &origin_log, "publish-proof", &found, "other@host", "", None).unwrap();
    let evidence_ref = format!("refs/wuji/evidence/{found}/publish-proof");
    let evidence = origin.read_ref(&evidence_ref).unwrap().unwrap();
    fs.write_whole(&origin.common_dir().unwrap().join("wuji/config.json"), br#"{"evidence":{"land":[],"publish":["publish-proof"],"hotfix":["hotfix-proof"]}}"#).unwrap();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let rule = EvidenceRule { land: vec![], publish: vec!["publish-proof".into()] };
    let hotfix_rule = HotfixRule { names: vec!["hotfix-proof".into()] };
    assert_eq!(publish_hotfix_recorded(&git, &log, Some((&origin, &origin_log)), &fs, &refs, "zit@host", true, false, Some(&rule), Some(&hotfix_rule), &hotfix).unwrap(), HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::OriginMoved { found: found.clone() })));
    assert_eq!(origin.read_ref("refs/heads/main").unwrap(), Some(found.clone()));
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(found));
    assert_eq!(git.read_ref(&evidence_ref).unwrap(), Some(evidence));
    assert!(origin.list_refs("refs/wuji/incoming/").unwrap().is_empty());
}

macro_rules! cases {
    ($($name:ident: $case:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() { guarded($case); }
    )+};
}
cases!(checked_out_hotfix_guarded_origin: "checked-out", published_into_guarded_origin: "published", guarded_origin_finishes_after_incoming_push: "incoming", held_origin_land_lock_leaves_nothing_open: "held",
    held_origin_land_lock_on_a_repeat_leaves_the_intent_open: "held-repeat",
    refused_by_origin_rule_missing_proof: "missing-proof", refused_by_origin_rule_missing_rule: "missing-rule");
