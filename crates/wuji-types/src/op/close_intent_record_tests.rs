// codechi:test zut
use crate::{close_intent_record, IntentClose, MarkedRecord, Oid, OpPhase, OpRecord, OpResult, OplogError, RefMove};

#[test]
fn close_intent_record_cases() {
    let intent = MarkedRecord {
        record: OpRecord {
            op_id: "push-1".into(), key: "publish:zone".into(), kind: "push".into(), actor: "agent".into(),
            reason: "publish".into(), at: 10, phase: OpPhase::Intent,
            moves: vec![RefMove {
                refname: "refs/heads/main".into(),
                old: Some(Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap()),
                new: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(),
            }],
            result: None,
        },
        values: vec![("token".into(), "abc".into())], remote: Some("origin".into()),
    };
    let refs = vec![("refs/heads/main".into(), Some(Oid::parse("cccccccccccccccccccccccccccccccccccccccc").unwrap())), ("refs/heads/other".into(), None)];
    for (name, id, close, expected) in [
        ("done", "push-1", IntentClose::Done, Some((OpPhase::Done, OpResult::Moved))),
        ("failed", "push-1", IntentClose::Failed { refs: refs.clone() }, Some((OpPhase::Failed, OpResult::NotMoved { refs }))),
        ("missing", "missing", IntentClose::Done, None),
    ] {
        let actual = close_intent_record(&[intent.clone()], id, close, 42);
        match expected {
            Some((phase, result)) => assert_eq!(actual.unwrap_or_else(|error| panic!("{name}: {error:?}")), MarkedRecord {
                record: OpRecord {
                    op_id: "push-1".into(), key: "publish:zone".into(), kind: "push".into(), actor: "agent".into(),
                    reason: "publish".into(), at: 42, phase,
                    moves: vec![RefMove {
                        refname: "refs/heads/main".into(),
                        old: Some(Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap()),
                        new: Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap(),
                    }],
                    result: Some(result),
                },
                values: vec![("token".into(), "abc".into())], remote: Some("origin".into()),
            }, "{name}"),
            None => assert!(matches!(actual, Err(OplogError::NotOpen { op_id }) if op_id == "missing"), "{name}"),
        }
    }
}
