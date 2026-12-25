// codechi:test zit
use crate::fixture::{hotfix_rule, record, refs, rule, Fixture, ACTOR, NOT_GUARDED};
use land::publish_hotfix_recorded;
use oplog_memory::LogMemory;
use wuji_api::LogOps;
use wuji_types::{
    CheckedPublish, HotfixJudged, HotfixOutcome, Op, OpPhase, OpResult, PublishError, PublishRecordedError, RefMove,
    RemoteIntentOutcome,
};

fn open_intent(case: u8) {
    let fx = Fixture::new();
    let log = LogMemory::new(&fx.git);
    let h = fx.hotfix();
    record(&fx.git, &log, "hotfix-proof", &h);
    let op = Op {
        op_id: "opened-hotfix-intent".into(),
        key: format!("publish-push:origin:refs/heads/main:{}:{h}", fx.base),
        kind: "publish-push".into(), actor: ACTOR.into(), reason: "interrupted hotfix push".into(), at: 1,
        moves: vec![RefMove { refname: "refs/heads/main".into(), old: Some(fx.base.clone()), new: h.clone() }],
    };
    assert!(matches!(log.open_remote_intent(&op, "origin").unwrap(), RemoteIntentOutcome::Opened(_)));
    if case == 1 { fx.push_remote_main(&h); }
    let result = publish_hotfix_recorded(&fx.git, &log, NOT_GUARDED, &fx.fs, &refs(), ACTOR, case != 2, false, Some(&rule()), Some(&hotfix_rule()), &h);
    if case == 2 {
        assert!(matches!(result, Err(PublishRecordedError::Publish(PublishError::PushIntent { op_id, phase: OpPhase::Intent })) if op_id == op.op_id));
        assert_eq!(fx.branch("main"), fx.base);
        assert_eq!(fx.branch("integration"), fx.base);
        assert_eq!(fx.remote_main(), fx.base);
    } else {
        assert_eq!(result.unwrap(), HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published { origin: h.clone(), integration_followed: true, pushed: true })));
        assert_eq!(fx.branch("main"), h);
        assert_eq!(fx.branch("integration"), h);
        assert_eq!(fx.remote_main(), h);
    }
    let records = log.read_marked_log().unwrap().records;
    let pushes: Vec<_> = records.iter().filter(|r| r.record.key == op.key).collect();
    let phases: Vec<_> = pushes.iter().map(|r| (r.record.phase, r.record.result.clone())).collect();
    let expected = match case {
        0 => vec![
            (OpPhase::Intent, None),
            (OpPhase::Failed, Some(OpResult::NotMoved { refs: vec![("refs/heads/main".into(), Some(fx.base.clone()))] })),
            (OpPhase::Intent, None), (OpPhase::Done, Some(OpResult::Moved)),
        ],
        1 => vec![(OpPhase::Intent, None), (OpPhase::Done, Some(OpResult::Moved))],
        _ => vec![(OpPhase::Intent, None)],
    };
    assert_eq!(phases, expected);
    assert!(pushes.iter().all(|r| r.remote.as_deref() == Some("origin")));
    assert_eq!(pushes[0].record.op_id, op.op_id);
    if case != 2 { assert_eq!(pushes[1].record.op_id, op.op_id); }
    else { assert!(records.iter().all(|r| r.record.kind != "publish-hotfix")); }
    if case == 0 {
        assert_ne!(pushes[2].record.op_id, op.op_id);
        assert_eq!(pushes[2].record.op_id, pushes[3].record.op_id);
    }
}

#[test]
fn open_at_base_is_failed_then_pushed() { open_intent(0); }
#[test]
fn open_at_hotfix_is_done_without_another_push() { open_intent(1); }
#[test]
fn open_intent_refuses_push_off() { open_intent(2); }
