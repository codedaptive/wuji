// codechi:test zit
use crate::fixture::{refs, Fixture, ACTOR};
use crate::guarded_origin_support::guarded_origin as guard;
use crate::non_bare_origin::non_bare_origin;
use crate::snapshot::snapshot;
use crate::require_none::REQUIRE_NONE;
use land::{publish_with_push_judged_recorded, CheckedPublish, HotfixRefusal, PublishAnswer, PublishError,
    PublishJudged, PublishOutcome, PublishRecordedError};

const RULE: &str = r#"{"evidence":{"land":[],"publish":["publish-proof"]}}"#;

#[cfg(unix)]
#[test]
fn publishes_into_guarded_origin() {
    use crate::install_stub::install_stub;
    use land::{record_evidence, RecordEvidenceAnswer};
    use oplog::{read_op_log, OpPhase, RefMove};

    let (fx, squash) = Fixture::landed();
    let new = squash.commit;
    let answer = record_evidence(&fx.git, "publish-proof", &new, ACTOR, "", None).unwrap();
    assert!(matches!(answer, RecordEvidenceAnswer::Recorded { .. }));
    let evidence_ref = format!("refs/wuji/evidence/{new}/publish-proof");
    let evidence = fx.git.read_ref(&evidence_ref).unwrap().unwrap();
    guard(&fx.remote, RULE);
    let common = fx.remote.common_dir().unwrap();
    install_stub(&common);
    let guard_paths = ["wuji/guard.json", "wuji/config.json", "hooks/reference-transaction"];
    let guard_bytes = guard_paths.map(|path| std::fs::read(common.join(path)).unwrap());
    assert_eq!(publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)).unwrap(),
        PublishJudged::Checked(CheckedPublish::Done(PublishOutcome {
            answer: PublishAnswer::Published { origin: new.clone() }, pushed: true,
        })));
    assert_eq!(fx.remote_main(), Some(new.clone()));
    assert_eq!(fx.remote.read_ref(&evidence_ref).unwrap(), Some(evidence.clone()));
    assert!(fx.remote.list_refs("refs/wuji/incoming/").unwrap().is_empty());
    let records = read_op_log(&common).unwrap().records;
    let fetched: Vec<_> = records.iter().filter(|r| r.kind == "evidence-fetched" && r.phase == OpPhase::Done).collect();
    assert_eq!(fetched.len(), 1);
    assert_eq!(fetched[0].moves, vec![RefMove { refname: evidence_ref, old: None, new: evidence }]);
    let received: Vec<_> = records.iter().filter(|r| r.kind == "publish-received" && r.phase == OpPhase::Done).collect();
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].moves, vec![RefMove { refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: new.clone() }]);
    assert_eq!(records.iter().filter(|r| r.kind == "incoming-cleared" && r.phase == OpPhase::Done).count(), 1);
    assert_eq!(fx.branch("main"), new);
    assert_eq!(fx.landing_json(), None);
    for (path, bytes) in guard_paths.into_iter().zip(guard_bytes) {
        assert_eq!(std::fs::read(common.join(path)).unwrap(), bytes, "{path}");
    }
}

#[cfg(unix)]
#[test]
fn held_origin_land_lock_leaves_nothing_open() {
    use crate::hold_origin_land::hold_origin_land;
    use oplog::{open_intents, read_op_log, release_lock, LockError, OplogError};

    let (fx, _) = Fixture::landed();
    let (_origin_repo, origin) = non_bare_origin(&fx.git, &fx.base, r#"{"evidence":{"land":[],"publish":[]}}"#);
    let (lock, holder) = hold_origin_land(&origin);
    let clone_before = snapshot(&fx.git);
    let origin_before = snapshot(&origin);
    let answer = publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE));
    release_lock(&lock).unwrap();
    assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::Oplog(
        OplogError::Lock(LockError::Held { holder: ref found, .. })
    ))) if found == &holder), "{answer:?}");
    let records = read_op_log(&fx.git.common_dir().unwrap()).unwrap().records;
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
    use crate::fixture::OPEN_PUSH_OP_ID;
    use crate::hold_origin_land::hold_origin_land;
    use oplog::{open_intents, read_op_log, release_lock, LockError, OplogError};

    let (fx, squash) = Fixture::landed();
    let (_origin_repo, origin) = non_bare_origin(&fx.git, &fx.base, r#"{"evidence":{"land":[],"publish":[]}}"#);
    fx.open_push_intent(&squash.commit);
    let (lock, holder) = hold_origin_land(&origin);
    let clone_before = snapshot(&fx.git);
    let origin_before = snapshot(&origin);
    let answer = publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE));
    release_lock(&lock).unwrap();
    assert!(matches!(answer, Err(PublishRecordedError::Publish(PublishError::Oplog(
        OplogError::Lock(LockError::Held { holder: ref found, .. })
    ))) if found == &holder), "{answer:?}");
    let records = read_op_log(&fx.git.common_dir().unwrap()).unwrap().records;
    let open = open_intents(&records);
    assert!(open.iter().any(|record| record.op_id == OPEN_PUSH_OP_ID), "{open:?}");
    assert_eq!(snapshot(&fx.git), clone_before);
    assert_eq!(snapshot(&origin), origin_before);
}

fn refused_by_origin_rule(config: &str, expected: &str) {
    use oplog::{acquire_lock, host_name, release_lock, KillPidProbe, LockName, LockRecord};
    let (fx, _) = Fixture::landed();
    let (_origin_repo, origin) = non_bare_origin(&fx.git, &fx.base, config);
    let landing = fx.landing_json();
    assert!(landing.is_some());
    let clone_before = snapshot(&fx.git);
    let origin_before = snapshot(&origin);
    let answer = publish_with_push_judged_recorded(&fx.git, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE));
    match answer {
        Err(PublishRecordedError::Publish(PublishError::PushRefused { refname, refusal })) => {
            assert_eq!(refname, "refs/heads/main");
            assert_eq!(refusal, HotfixRefusal::Guard(expected.into()));
        }
        other => panic!("expected origin rule refusal, got {other:?}"),
    }
    assert_eq!(snapshot(&fx.git), clone_before);
    assert_eq!(snapshot(&origin), origin_before);
    assert_eq!(fx.landing_json(), landing);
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
    refused_by_origin_rule_missing_proof: RULE, "the origin's rule lacks publish-proof";
    refused_by_origin_rule_missing_rule: r#"{}"#, "the origin has no evidence rule";
);
