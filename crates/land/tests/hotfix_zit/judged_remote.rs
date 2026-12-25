// codechi:test zit
use git_memory::GitMemory;
use land::{publish_hotfix_recorded, record_evidence};
use oplog_memory::LogMemory;
use system_memory::Memory;
use wuji_api::{GitFolder, GitObjects, GitRefs, GitRemote, LogOps};
use wuji_types::{
    CheckedPublish, EvidenceRule, HotfixJudged, HotfixOutcome, HotfixRule, LandRefs, OplogError, PublishRecordedError,
    PushLease, PushRef, RefUpdate,
};

fn judged(case: &str) {
    let git = GitMemory::new("/repo");
    let remote = GitMemory::new("/remote");
    git.add_remote("origin", &remote);
    let log = LogMemory::new(&git);
    let fs = Memory::new();
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: base.clone() }]).unwrap();
    git.put_on_branch(std::path::Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
    let local = git.commit_tree(&tree, &[base.clone()], "local", None, None).unwrap();
    let hotfix = git.commit_tree(&tree, &[local.clone()], "hotfix", None, None).unwrap();
    git.update_refs(&["refs/heads/main", "refs/heads/integration"].map(|name| RefUpdate { refname: name.into(), old: None, new: local.clone() })).unwrap();
    if case != "absent" {
        git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(base.clone()), lease: PushLease::Absent }], None, true).unwrap();
    }
    let found = if case.starts_with("diverged") {
        let other = git.commit_tree(&tree, &[base.clone()], "other", None, None).unwrap();
        git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(other.clone()), lease: PushLease::Unleased }], None, true).unwrap();
        Some(other)
    } else if case == "absent" { None } else { Some(base.clone()) };
    record_evidence(&git, &log, "hotfix-proof", &hotfix, "zit@host", "", None).unwrap();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let rule = EvidenceRule { land: vec![], publish: vec![] };
    let hotfix_rule = HotfixRule { names: vec!["hotfix-proof".into()] };
    let origin: Option<(&GitMemory, &LogMemory<'_, GitMemory>)> = None;
    let answer = publish_hotfix_recorded(&git, &log, origin, &fs, &refs, "zit@host", true, case == "diverged-catch-up", Some(&rule), Some(&hotfix_rule), &hotfix).unwrap();
    if case.starts_with("diverged") {
        assert_eq!(answer, HotfixJudged::RemoteDiverged { found: found.clone().unwrap(), expected: local.clone() });
    } else {
        assert_eq!(answer, HotfixJudged::RemoteBehind { found: found.clone(), expected: local.clone() });
    }
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(local.clone()));
    assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(local.clone()));
    assert_eq!(remote.read_ref("refs/heads/main").unwrap(), found);
    assert!(wuji_types::open_intents(&log.read_op_log().unwrap().records).iter().all(|r| r.kind != "publish-push"));
    if !case.starts_with("diverged") {
        assert_eq!(publish_hotfix_recorded(&git, &log, origin, &fs, &refs, "zit@host", true, true, Some(&rule), Some(&hotfix_rule), &hotfix).unwrap(), HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: hotfix.clone(), integration_followed: true, pushed: true })));
        assert_eq!(remote.read_ref("refs/heads/main").unwrap(), Some(hotfix.clone()));
        assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(hotfix.clone()));
        assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(hotfix.clone()));
        assert_eq!(remote.commit_info(&hotfix).unwrap().parents, vec![local.clone()]);
        assert_eq!(remote.commit_info(&local).unwrap().parents, vec![base.clone()]);
    }
}

#[test]
fn hotfix_push_landed_close_failed() {
    let git = GitMemory::new("/repo");
    let remote = GitMemory::new("/remote");
    git.add_remote("origin", &remote);
    let log = LogMemory::new(&git);
    let fs = Memory::new();
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: base.clone() }]).unwrap();
    git.put_on_branch(std::path::Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
    let hotfix = git.commit_tree(&tree, &[base.clone()], "hotfix", None, None).unwrap();
    git.update_refs(&["refs/heads/main", "refs/heads/integration"].map(|name| RefUpdate { refname: name.into(), old: None, new: base.clone() })).unwrap();
    git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(base.clone()), lease: PushLease::Absent }], None, true).unwrap();
    record_evidence(&git, &log, "hotfix-proof", &hotfix, "zit@host", "", None).unwrap();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let rule = EvidenceRule { land: vec![], publish: vec![] };
    let hotfix_rule = HotfixRule { names: vec!["hotfix-proof".into()] };
    let origin: Option<(&GitMemory, &LogMemory<'_, GitMemory>)> = None;
    log.fail_once("close_intent", OplogError::StepRefused { why: "close failed".into() });
    let answer = publish_hotfix_recorded(&git, &log, origin, &fs, &refs, "zit@host", true, false, Some(&rule), Some(&hotfix_rule), &hotfix);
    let records = log.read_op_log().unwrap().records;
    let open: Vec<_> = wuji_types::open_intents(&records).into_iter().filter(|r| r.kind == "publish-push").collect();
    assert_eq!(open.len(), 1);
    match answer {
        Err(PublishRecordedError::PushNotRecorded { op_id, pushed: true }) => {
            assert_eq!(op_id, open[0].op_id);
            assert!(log.open_intent(&op_id).unwrap().is_some());
        }
        other => panic!("expected pushed PushNotRecorded: {other:?}"),
    }
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(base.clone()));
    assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(base));
    assert_eq!(remote.read_ref("refs/heads/main").unwrap(), Some(hotfix));
}

#[test]
fn evidenced_remote_ahead_is_origin_moved() {
    let git = GitMemory::new("/repo");
    let remote = GitMemory::new("/remote");
    git.add_remote("origin", &remote);
    let log = LogMemory::new(&git);
    let fs = Memory::new();
    let tree = git.tree_of_files(&[]).unwrap();
    let base = git.commit_tree(&tree, &[], "base", None, None).unwrap();
    git.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: base.clone() }]).unwrap();
    git.put_on_branch(std::path::Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
    let squash = git.commit_tree(&tree, &[base.clone()], "squash", None, None).unwrap();
    let hotfix = git.commit_tree(&tree, &[base.clone()], "hotfix", None, None).unwrap();
    let found = git.commit_tree(&tree, &[base.clone()], "other", None, None).unwrap();
    git.update_refs(&[
        RefUpdate { refname: "refs/heads/main".into(), old: None, new: base.clone() },
        RefUpdate { refname: "refs/heads/integration".into(), old: None, new: squash.clone() },
    ]).unwrap();
    record_evidence(&git, &log, "hotfix-proof", &hotfix, "zit@host", "", None).unwrap();
    git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(found.clone()), lease: PushLease::Absent }], None, true).unwrap();
    let remote_log = LogMemory::new(&remote);
    record_evidence(&remote, &remote_log, "hotfix-proof", &found, "other@host", "", None).unwrap();
    let evidence_ref = format!("refs/wuji/evidence/{found}/hotfix-proof");
    let evidence = remote.read_ref(&evidence_ref).unwrap().unwrap();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let rule = EvidenceRule { land: vec![], publish: vec!["publish-proof".into()] };
    let hotfix_rule = HotfixRule { names: vec!["hotfix-proof".into()] };
    let origin: Option<(&GitMemory, &LogMemory<'_, GitMemory>)> = None;
    assert_eq!(publish_hotfix_recorded(&git, &log, origin, &fs, &refs, "zit@host", true, false, Some(&rule), Some(&hotfix_rule), &hotfix).unwrap(), HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::OriginMoved { found: found.clone() })));
    assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(found.clone()));
    assert_eq!(remote.read_ref("refs/heads/main").unwrap(), Some(found));
    assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(squash));
    assert_eq!(git.read_ref(&evidence_ref).unwrap(), Some(evidence));
    assert!(wuji_types::open_intents(&log.read_op_log().unwrap().records).iter().all(|r| r.kind != "publish-push"));
}

macro_rules! cases {
    ($($name:ident: $case:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() { judged($case); }
    )+};
}
cases!(behind_then_catch_up: "behind", absent_then_catch_up: "absent",
    diverged_without_catch_up: "diverged", diverged_with_catch_up: "diverged-catch-up");
