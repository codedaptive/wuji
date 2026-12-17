// codechi:test zut
use super::{received_answer, Received};
use crate::landing::{LandError, PublishError};
use gitio::Oid;
use oplog::{ApplyOutcome, OpPhase, OpRecord, OpResult, OplogError, RefMove};

#[test]
fn received_answer_rows() {
    let done = OpRecord {
        op_id: "op-1".into(),
        key: "publish-hotfix-received:op-1".into(),
        kind: "publish-hotfix-received".into(),
        actor: "actor".into(),
        reason: "receive hotfix".into(),
        at: 5,
        phase: OpPhase::Done,
        moves: vec![RefMove {
            refname: "refs/heads/main".into(),
            old: Some(Oid::parse("1111111111111111111111111111111111111111").unwrap()),
            new: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
        }],
        result: Some(OpResult::Moved),
    };
    let failed = OpRecord {
        phase: OpPhase::Failed,
        result: Some(OpResult::Stale { refname: "refs/heads/other".into(), actual: None }),
        ..done.clone()
    };
    enum Expected {
        Received(Received),
        Repeated(OpRecord),
        BadMove,
    }
    let cases = [
        ("done", Ok(ApplyOutcome::Done(done.clone())), Expected::Received(Received::Landed)),
        (
            "stale",
            Ok(ApplyOutcome::Failed(failed)),
            Expected::Received(Received::Refused {
                refname: "refs/heads/main".into(),
                refusal: "refs/heads/main was not at its expected value in the origin".into(),
            }),
        ),
        (
            "protected",
            Err(OplogError::Protected {
                refname: "refs/heads/other".into(),
                current: Some(Oid::parse("1111111111111111111111111111111111111111").unwrap()),
                new: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
                by: "publish-hotfix".into(),
            }),
            Expected::Received(Received::Refused {
                refname: "refs/heads/main".into(),
                refusal: "ref refs/heads/other is protected by publish-hotfix: moving it from 1111111111111111111111111111111111111111 to 2222222222222222222222222222222222222222 is not a fast-forward; nothing was changed; move it only to a commit that has 1111111111111111111111111111111111111111 as an ancestor".into(),
            }),
        ),
        ("repeated", Ok(ApplyOutcome::Repeated(done.clone())), Expected::Repeated(done)),
        (
            "other error",
            Err(OplogError::BadMove { refname: "bad-ref".into(), reason: "invalid".into() }),
            Expected::BadMove,
        ),
    ];
    for (name, outcome, expected) in cases {
        let got = received_answer(outcome, "refs/heads/main".into());
        match (got, expected) {
            (Ok(got), Expected::Received(expected)) => assert_eq!(got, expected, "{name}"),
            (Err(PublishError::Land(LandError::OpRepeated(got))), Expected::Repeated(expected)) => {
                assert_eq!(got, expected, "{name}");
            }
            (Err(PublishError::Land(LandError::Oplog(OplogError::BadMove { refname, reason }))), Expected::BadMove) => {
                assert_eq!((refname.as_str(), reason.as_str()), ("bad-ref", "invalid"), "{name}");
            }
            (got, _) => panic!("{name}: unexpected result {got:?}"),
        }
    }
}
