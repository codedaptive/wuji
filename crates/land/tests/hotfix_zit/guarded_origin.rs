// codechi:test zit
use crate::fixture::{hotfix_rule, record, refs, Fixture, ACTOR};
use crate::guarded_origin_support::guarded_origin as guard;
use crate::non_bare_origin::non_bare_origin;
use crate::snapshot::snapshot;
use crate::plain_git::{plain, set_identity};
use crate::require_none::REQUIRE_NONE;
use gitio::Git;
use land::{publish_hotfix_recorded, CheckedPublish, EvidenceRule, HotfixJudged, HotfixOutcome, HotfixRefusal};
use oplog::{open_intents, read_op_log, OpPhase, RefMove};

const GUARDED_RULE: &str = r#"{"evidence":{"land":[],"publish":["publish-proof"],"hotfix":["hotfix-proof"]}}"#;

#[test]
fn published_into_guarded_origin() {
    let fx = Fixture::new();
    plain(&fx.repo.path, &["push", "origin", "refs/heads/integration:refs/heads/integration", "refs/heads/main:refs/heads/other"], &[]);
    guard(&fx.remote, GUARDED_RULE);
    let h = fx.hotfix();
    let evidence = record(&fx.git, "hotfix-proof", &h);
    let evidence_ref = format!("refs/wuji/evidence/{h}/hotfix-proof");
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: h.clone(), integration_followed: true, pushed: true })));
    assert_eq!(fx.branch("main"), h);
    assert_eq!(fx.branch("integration"), h);
    assert_eq!(fx.remote_main(), h);
    assert_eq!(fx.remote.read_ref("refs/heads/integration").unwrap(), Some(fx.base.clone()));
    assert_eq!(fx.remote.read_ref("refs/heads/other").unwrap(), Some(fx.base.clone()));
    assert_eq!(fx.remote.read_ref(&evidence_ref).unwrap(), Some(evidence.clone()));
    assert!(fx.remote.list_refs("refs/wuji/incoming/").unwrap().is_empty());
    let records = read_op_log(&fx.remote.repo).unwrap().records;
    let fetched = records.iter().find(|r| r.kind == "evidence-fetched" && r.phase == OpPhase::Done).unwrap();
    assert_eq!(fetched.moves, vec![RefMove { refname: evidence_ref, old: None, new: evidence }]);
    let received = records.iter().find(|r| r.kind == "publish-hotfix-received" && r.phase == OpPhase::Done).unwrap();
    assert_eq!(received.moves, vec![RefMove { refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: h }]);
    assert!(records.iter().any(|r| r.kind == "incoming-cleared" && r.phase == OpPhase::Done));
    let clone_records = read_op_log(&fx.common).unwrap().records;
    assert!(clone_records.iter().any(|r| r.kind == "publish-push" && r.phase == OpPhase::Done));
    assert!(open_intents(&clone_records).iter().all(|r| r.kind != "publish-push"));
}

#[cfg(unix)]
#[test]
fn held_origin_land_lock_leaves_nothing_open() {
    use crate::hold_origin_land::hold_origin_land;
    use land::{PublishError, PublishRecordedError};
    use oplog::{release_lock, LockError, OplogError};

    let fx = Fixture::new();
    let (_origin_repo, origin) = non_bare_origin(&fx.git, &fx.base, GUARDED_RULE);
    let h = fx.hotfix();
    record(&fx.git, "hotfix-proof", &h);
    let (lock, holder) = hold_origin_land(&origin);
    let clone_before = snapshot(&fx.git);
    let origin_before = snapshot(&origin);
    let answer = publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h);
    release_lock(&lock).unwrap();
    assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::Oplog(
        OplogError::Lock(LockError::Held { holder: ref found, .. })
    ))) if found == &holder), "{answer:?}");
    let records = read_op_log(&fx.common).unwrap().records;
    assert!(records.iter().all(|record| record.kind != "publish-push"), "{records:?}");
    assert!(open_intents(&records).is_empty(), "{records:?}");
    assert!(origin.list_refs("refs/wuji/incoming/").unwrap().is_empty());
    assert_eq!(snapshot(&fx.git), clone_before);
    assert_eq!(snapshot(&origin), origin_before);
    assert_eq!(origin.read_ref("refs/heads/main").unwrap(), Some(fx.base.clone()));
}

#[cfg(unix)]
#[test]
fn held_origin_land_lock_on_a_repeat_leaves_the_intent_open() {
    use crate::hold_origin_land::hold_origin_land;
    use land::{PublishError, PublishRecordedError};
    use oplog::{open_remote_intent, release_lock, LockError, Op, OplogError, RemoteIntentOutcome};

    let fx = Fixture::new();
    let (_origin_repo, origin) = non_bare_origin(&fx.git, &fx.base, GUARDED_RULE);
    let h = fx.hotfix();
    record(&fx.git, "hotfix-proof", &h);
    let op = Op {
        op_id: "opened-hotfix-intent".into(),
        key: format!("publish-push:origin:refs/heads/main:{}:{h}", fx.base),
        kind: "publish-push".into(),
        actor: ACTOR.into(),
        reason: "interrupted hotfix push".into(),
        at: 1,
        moves: vec![RefMove { refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: h.clone() }],
    };
    assert!(matches!(open_remote_intent(&fx.git, &fx.common, &op, "origin").unwrap(), RemoteIntentOutcome::Opened(_)));
    let (lock, holder) = hold_origin_land(&origin);
    let clone_before = snapshot(&fx.git);
    let origin_before = snapshot(&origin);
    let answer = publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h);
    release_lock(&lock).unwrap();
    assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::Oplog(
        OplogError::Lock(LockError::Held { holder: ref found, .. })
    ))) if found == &holder), "{answer:?}");
    let records = read_op_log(&fx.common).unwrap().records;
    let open = open_intents(&records);
    assert!(open.iter().any(|record| record.op_id == op.op_id), "{open:?}");
    assert_eq!(snapshot(&fx.git), clone_before);
    assert_eq!(snapshot(&origin), origin_before);
}

fn refused_by_origin_rule(config: &str, expected: &str) {
    use oplog::{acquire_lock, host_name, release_lock, KillPidProbe, LockName, LockRecord};
    let fx = Fixture::new();
    let (_origin_repo, origin) = non_bare_origin(&fx.git, &fx.base, config);
    let h = fx.hotfix();
    record(&fx.git, "hotfix-proof", &h);
    let clone_before = snapshot(&fx.git);
    let origin_before = snapshot(&origin);
    let answer = publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h);
    match answer {
        Ok(HotfixJudged::PushRefused { refname, refusal }) => {
            assert_eq!(refname, "refs/heads/main");
            assert_eq!(refusal, HotfixRefusal::Guard(expected.into()));
        }
        other => panic!("expected origin rule refusal, got {other:?}"),
    }
    assert_eq!(snapshot(&fx.git), clone_before);
    assert_eq!(snapshot(&origin), origin_before);
    let holder = LockRecord { pid: std::process::id(), host: host_name().unwrap(), key: "free-check".into(), since: 100, start: None };
    let lock = acquire_lock(&origin.common_dir().unwrap(), &LockName::Land, &holder, &KillPidProbe).unwrap();
    release_lock(&lock).unwrap();
}

macro_rules! refusal_cases {
    ($($name:ident: $config:expr, $expected:expr);+ $(;)?) => {$ (
        #[test]
        fn $name() { refused_by_origin_rule($config, $expected); }
    )+};
}
refusal_cases!(
    refused_by_origin_rule_missing_proof: r#"{"evidence":{"land":[],"publish":["publish-proof"]}}"#, "the origin's rule lacks publish-proof";
    refused_by_origin_rule_missing_rule: r#"{}"#, "the origin has no evidence rule";
);

#[cfg(unix)]
#[test]
fn guarded_origin_hook_refusal() {
    use std::os::unix::fs::PermissionsExt;

    let fx = Fixture::new();
    guard(&fx.remote, GUARDED_RULE);
    let h = fx.hotfix();
    record(&fx.git, "hotfix-proof", &h);
    let hook = fx.remote.repo.join("hooks/reference-transaction");
    std::fs::write(&hook, "#!/bin/sh\nif [ \"$1\" = prepared ]; then\n  while read -r old new ref; do\n    if [ \"$ref\" = refs/heads/main ]; then\n      echo 'origin guard refused main' >&2\n      exit 1\n    fi\n  done\nfi\nexit 0\n").unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    let answer = publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h);
    match answer {
        Ok(HotfixJudged::PushRefused { refname, refusal }) => {
            assert_eq!(refname, "refs/heads/main");
            assert_eq!(refusal, HotfixRefusal::Guard("origin guard refused main".into()));
        }
        other => panic!("expected origin hook refusal, got {other:?}"),
    }
    assert_eq!(fx.remote_main(), fx.base);
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.branch("integration"), fx.base);
    assert!(fx.remote.list_refs("refs/wuji/incoming/").unwrap().is_empty());
    let records = read_op_log(&fx.common).unwrap().records;
    let push: Vec<_> = records.iter().filter(|r| r.kind == "publish-push").collect();
    assert_eq!(push.iter().map(|r| r.phase).collect::<Vec<_>>(), vec![OpPhase::Intent, OpPhase::Failed]);
    assert_eq!(push[0].op_id, push[1].op_id);
    assert!(open_intents(&records).iter().all(|r| r.kind != "publish-push"));
    assert!(records.iter().all(|r| r.kind != "publish-hotfix"));
}

#[test]
fn guarded_origin_moved_with_evidence_is_taken_in() {
    let fx = Fixture::new();
    let h = fx.hotfix();
    record(&fx.git, "hotfix-proof", &h);
    let found = fx.someone_else_pushes_on(&fx.base, &[("a.txt", "base\n"), ("other.txt", "other\n")], "main");
    let other_path = fx.elsewhere.path.join("other");
    set_identity(&other_path);
    plain(&other_path, &["config", "user.name", "Other"], &[]);
    plain(&other_path, &["config", "user.email", "other@example.invalid"], &[]);
    let other = Git::new(&other_path);
    let evidence = record(&other, "publish-proof", &found);
    let evidence_ref = format!("refs/wuji/evidence/{found}/publish-proof");
    plain(&other_path, &["push", "origin", &format!("{evidence_ref}:{evidence_ref}")], &[]);
    guard(&fx.remote, GUARDED_RULE);
    let rule = EvidenceRule { land: vec![], publish: vec!["publish-proof".into()] };
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&rule), Some(&hotfix_rule()), &h).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::OriginMoved { found: found.clone() })));
    assert_eq!(fx.remote_main(), found);
    assert_eq!(fx.branch("main"), found);
    assert_eq!(fx.git.read_ref(&evidence_ref).unwrap(), Some(evidence));
    assert!(fx.remote.list_refs("refs/wuji/incoming/").unwrap().is_empty());
}

#[test]
fn guarded_origin_finishes_after_incoming_push() {
    let fx = Fixture::new();
    guard(&fx.remote, GUARDED_RULE);
    let h = fx.hotfix();
    let evidence = record(&fx.git, "hotfix-proof", &h);
    plain(&fx.repo.path, &["push", "--atomic", "origin", &format!("{h}:refs/wuji/incoming/{h}/commit"),
        &format!("{evidence}:refs/wuji/incoming/{h}/evidence/hotfix-proof")], &[]);
    assert_eq!(publish_hotfix_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h).unwrap(),
        HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: h.clone(), integration_followed: true, pushed: true })));
    assert_eq!(fx.remote_main(), h);
    assert_eq!(fx.remote.read_ref(&format!("refs/wuji/evidence/{h}/hotfix-proof")).unwrap(), Some(evidence));
    assert_eq!(read_op_log(&fx.remote.repo).unwrap().records.iter()
        .filter(|r| r.kind == "publish-hotfix-received" && r.phase == OpPhase::Done).count(), 1);
    assert!(fx.remote.list_refs("refs/wuji/incoming/").unwrap().is_empty());
}
