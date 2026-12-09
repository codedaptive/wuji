use crate::fixture::{hotfix_rule, record, refs, Fixture, ACTOR};
use crate::plain_git::plain;
use crate::require_none::REQUIRE_NONE;
use land::{publish_hotfix_recorded, CheckedPublish, HotfixJudged, HotfixOutcome, PublishError, PublishRecordedError};
use oplog::{open_remote_intent, read_marked_log, Op, OpPhase, OpResult, RefMove, RemoteIntentOutcome};

macro_rules! intent_case {
    ($name:ident, $case:expr) => {
        #[test]
        fn $name() { open_intent($case); }
    };
}
intent_case!(open_at_base_is_failed_then_pushed, 0);
intent_case!(open_at_hotfix_is_done_without_another_push, 1);
intent_case!(open_intent_refuses_push_off, 2);

fn open_intent(case: u8) {
    let fx = Fixture::new();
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
    if case == 1 {
        plain(&fx.repo.path, &["push", "origin", &format!("{h}:refs/heads/main")], &[]);
    }
    let result = publish_hotfix_recorded(&fx.git, &refs(), ACTOR, case != 2, false, Some(&REQUIRE_NONE), Some(&hotfix_rule()), &h);
    if case == 2 {
        assert!(matches!(result, Err(PublishRecordedError::Publish(PublishError::PushIntent { op_id, phase: OpPhase::Intent })) if op_id == op.op_id));
        assert_eq!(fx.branch("main"), fx.base);
        assert_eq!(fx.branch("integration"), fx.base);
        assert_eq!(fx.remote_main(), fx.base);
    } else {
        assert_eq!(result.unwrap(), HotfixJudged::Checked(CheckedPublish::Done(HotfixOutcome::Published {
            origin: h.clone(), integration_followed: true, pushed: true,
        })));
        assert_eq!(fx.branch("main"), h);
        assert_eq!(fx.branch("integration"), h);
        assert_eq!(fx.remote_main(), h);
    }
    let records = read_marked_log(&fx.common).unwrap().records;
    let pushes: Vec<_> = records.iter().filter(|r| r.record.key == op.key).collect();
    let phases: Vec<_> = pushes.iter().map(|r| (r.record.phase, r.record.result.clone())).collect();
    let expected = match case {
        0 => vec![
            (OpPhase::Intent, None),
            (OpPhase::Failed, Some(OpResult::NotMoved { refs: vec![("refs/heads/main".into(), Some(fx.base.clone()))] })),
            (OpPhase::Intent, None),
            (OpPhase::Done, Some(OpResult::Moved)),
        ],
        1 => vec![(OpPhase::Intent, None), (OpPhase::Done, Some(OpResult::Moved))],
        _ => vec![(OpPhase::Intent, None)],
    };
    assert_eq!(phases, expected);
    assert!(pushes.iter().all(|r| r.remote.as_deref() == Some("origin")));
    assert_eq!(pushes[0].record.op_id, op.op_id);
    if case != 2 {
        assert_eq!(pushes[1].record.op_id, op.op_id);
    } else {
        assert!(records.iter().all(|r| r.record.kind != "publish-hotfix"));
    }
    if case == 0 {
        assert_ne!(pushes[2].record.op_id, op.op_id);
        assert_eq!(pushes[2].record.op_id, pushes[3].record.op_id);
    }
}
