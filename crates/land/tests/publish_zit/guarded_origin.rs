// codechi:test zit
use git_memory::GitMemory;
use land::{publish_with_push_judged_recorded, record_evidence};
use oplog_memory::LogMemory;
use system_memory::Memory;
use std::path::Path;
use std::sync::Arc;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{CheckedPublish, EvidenceRule, HotfixRefusal, LandRefs, LockError, LockName, LockRecord, Op, OplogError, PublishAnswer, PublishError, PublishJudged, PublishOutcome, PublishRecordedError, PushLease, PushRef, RecordEvidenceAnswer, RefMove, RefUpdate};

fn publish_to_guarded_origin_obeys_its_rule_and_lock(case: &str) {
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
        let new = git.commit_tree(&tree, &[base.clone()], "squash", None, None).unwrap();
        git.push_labelled("origin", &[PushRef { refname: "refs/heads/main".into(), new: Some(base.clone()), lease: PushLease::Absent }], None, true).unwrap();
        let updates = [("refs/heads/main", &base), ("refs/heads/integration", &new), ("refs/wuji/squash/land", &new)]
            .map(|(name, oid)| RefUpdate { refname: name.into(), new: oid.clone(), old: None });
        git.update_refs(&updates).unwrap();
        git.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: base.clone() }]).unwrap();
        git.put_on_branch(Path::new("/repo"), "refs/heads/wuji-top", None).unwrap();
        origin.update_refs(&[RefUpdate { refname: "refs/heads/wuji-top".into(), old: None, new: base.clone() }]).unwrap();
        origin.put_on_branch(Path::new("/origin"), "refs/heads/wuji-top", None).unwrap();
        let path = git.common_dir().unwrap().join("wuji/landing.json");
        let state = format!("{{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"{new}\",\"origin_at_start\":\"{base}\",\"integration\":\"{new}\"}}\n");
        fs.write_whole(&path, state.as_bytes()).unwrap();
        let common = origin.common_dir().unwrap();
        let config = if case == "missing-rule" { "{}" } else { r#"{"evidence":{"land":[],"publish":["publish-proof"]}}"# };
        fs.write_whole(&common.join("wuji/config.json"), config.as_bytes()).unwrap();
        if case == "published" || case == "checked-out" {
            assert!(matches!(record_evidence(&git, &log, "publish-proof", &new, "zit@host", "", None).unwrap(), RecordEvidenceAnswer::Recorded { .. }));
        }
        if case == "held-repeat" {
            let op = Op { op_id: "open-push".into(), key: format!("publish-push:origin:refs/heads/main:{base}:{new}"), kind: "publish-push".into(), actor: "zit@host".into(), reason: "publish".into(), at: 1, moves: vec![RefMove { refname: "refs/heads/main".into(), old: Some(base.clone()), new: new.clone() }] };
            log.open_remote_intent(&op, "origin").unwrap();
        }
        let holder = LockRecord { pid: 7, host: "other".into(), key: "held".into(), since: 1, start: None };
        if case.starts_with("held") { origin_log.hold_lock(&LockName::Land, holder.clone()); }
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let rule = EvidenceRule { land: vec![], publish: vec![] };
        let checkout = Path::new("/origin/linked");
        if case == "checked-out" {
            origin.worktree_add(checkout, &base, None).unwrap();
            origin.put_on_branch(checkout, "refs/heads/main", None).unwrap();
        }
        let before = log.read_op_log().unwrap().records;
        let branches = ["refs/heads/main", "refs/heads/integration"];
        let local_before = branches.map(|name| git.read_ref(name).unwrap());
        let origin_before = branches.map(|name| origin.read_ref(name).unwrap());
        let answer = publish_with_push_judged_recorded(&git, &log, Some((&origin, &origin_log)), &fs, &refs, "zit@host", true, false, Some(&rule));
        if case == "checked-out" {
            assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::CheckedOut { branch, paths })) if branch == "main" && paths == vec![checkout.to_path_buf()]));
            assert_eq!(log.read_op_log().unwrap().records, before);
            assert_eq!(branches.map(|name| git.read_ref(name).unwrap()), local_before);
            assert_eq!(branches.map(|name| origin.read_ref(name).unwrap()), origin_before);
            assert!(origin_log.read_op_log().unwrap().records.is_empty());
            assert!(origin.list_refs("refs/wuji/incoming/").unwrap().is_empty());
        } else if case.starts_with("held") {
            assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::Oplog(OplogError::Lock(LockError::Held { holder: found, .. })))) if found == holder));
            if case == "held" {
                let records = log.read_op_log().unwrap().records;
                assert!(records.iter().all(|record| record.kind != "publish-push"));
                assert!(wuji_types::open_intents(&records).is_empty());
            } else {
                assert!(log.open_intent("open-push").unwrap().is_some());
            }
            assert!(origin.list_refs("refs/wuji/incoming/").unwrap().is_empty());
        } else if case != "published" {
            let why = if case == "missing-rule" { "the origin has no evidence rule" } else { "the origin's rule lacks publish-proof" };
            assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::PushRefused { refname, refusal: HotfixRefusal::Guard(text) })) if refname == "refs/heads/main" && text == why));
        } else {
            assert_eq!(answer.unwrap(), PublishJudged::Checked(CheckedPublish::Done(PublishOutcome { answer: PublishAnswer::Published { origin: new.clone() }, pushed: true })));
            let name = format!("refs/wuji/evidence/{new}/publish-proof");
            assert_eq!(origin.read_ref(&name).unwrap(), git.read_ref(&name).unwrap());
            assert!(origin.read_ref(&name).unwrap().is_some());
            assert!(origin.list_refs("refs/wuji/incoming/").unwrap().is_empty());
        }
        if case != "published" {
            assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(base.clone()));
            assert_eq!(origin.read_ref("refs/heads/main").unwrap(), Some(base));
            assert_eq!(fs.read(&path).unwrap(), Some(state.into_bytes()));
        } else {
            assert_eq!(origin.read_ref("refs/heads/main").unwrap(), Some(new));
            assert_eq!(fs.read(&path).unwrap(), None);
        }
}

macro_rules! cases {
    ($($name:ident: $case:expr),+ $(,)?) => {$(
        #[test]
        fn $name() { publish_to_guarded_origin_obeys_its_rule_and_lock($case); }
    )+};
}
cases!(
    checked_out_guarded_publish: "checked-out",
    guarded_publish: "published",
    guarded_missing_proof: "missing-proof",
    guarded_missing_rule: "missing-rule",
    guarded_lock_held: "held",
    guarded_lock_held_with_open_intent: "held-repeat",
);
