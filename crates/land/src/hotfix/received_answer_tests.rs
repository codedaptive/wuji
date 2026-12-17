// codechi:test zut
use super::{received_answer, Received};
use crate::landing::{LandError, PublishError};
use gitio::{GitError, Oid};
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
        Git(GitError),
    }
    let cases = [
        ("done", Ok(ApplyOutcome::Done(done.clone())), Expected::Received(Received::Landed)),
        (
            "stale",
            Ok(ApplyOutcome::Failed(failed.clone())),
            Expected::Received(Received::Moved { found: None }),
        ),
        (
            "stale with actual",
            Ok(ApplyOutcome::Failed(OpRecord {
                result: Some(OpResult::Stale {
                    refname: "refs/heads/main".into(),
                    actual: Some(Oid::parse("3333333333333333333333333333333333333333").unwrap()),
                }),
                ..failed
            })),
            Expected::Received(Received::Moved {
                found: Some(Oid::parse("3333333333333333333333333333333333333333").unwrap()),
            }),
        ),
        (
            "hook refusal",
            Err(OplogError::Git(GitError {
                args: vec!["update-ref".into(), "--stdin".into()],
                code: Some(128),
                stderr: "ccwuji guard-hook: refused\n  refs/heads/main may move only under a Wuji op\nfatal: ref updates aborted by hook\n".into(),
            })),
            Expected::Received(Received::Refused {
                refname: "refs/heads/main".into(),
                refusal: "ccwuji guard-hook: refused\nrefs/heads/main may move only under a Wuji op".into(),
            }),
        ),
        (
            "update_ref hook refusal",
            Err(OplogError::Git(GitError {
                args: vec!["update-ref".into(), "--stdin".into()],
                code: Some(128),
                stderr: "ccwuji guard-hook: refused\nfatal: update_ref failed for ref 'refs/heads/main': ref updates aborted by hook\n".into(),
            })),
            Expected::Received(Received::Refused {
                refname: "refs/heads/main".into(),
                refusal: "ccwuji guard-hook: refused".into(),
            }),
        ),
        (
            "hook refusal with owner and next",
            Err(OplogError::Git(GitError {
                args: vec!["update-ref".into(), "--stdin".into()],
                code: Some(128),
                stderr: "why line one\nowner: wuji guard\nnext: run ccwuji ...\nfatal: in 'prepared' phase, update aborted by the reference-transaction hook\n".into(),
            })),
            Expected::Received(Received::Refused {
                refname: "refs/heads/main".into(),
                refusal: "why line one".into(),
            }),
        ),
        (
            "hook refusal retains guard fatal line",
            Err(OplogError::Git(GitError {
                args: vec!["update-ref".into(), "--stdin".into()],
                code: Some(128),
                stderr: "fatal: the guard says no\nfatal: ref updates aborted by hook\n".into(),
            })),
            Expected::Received(Received::Refused {
                refname: "refs/heads/main".into(),
                refusal: "fatal: the guard says no".into(),
            }),
        ),
        (
            "plain git error",
            Err(OplogError::Git(GitError {
                args: vec!["update-ref".into()],
                code: Some(128),
                stderr: "fatal: unrelated git error\n".into(),
            })),
            Expected::Git(GitError {
                args: vec!["update-ref".into()],
                code: Some(128),
                stderr: "fatal: unrelated git error\n".into(),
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
    let mut failures = Vec::new();
    for (name, outcome, expected) in cases {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let got = received_answer(outcome, "refs/heads/main".into());
            match (got, expected) {
                (Ok(got), Expected::Received(expected)) => assert_eq!(got, expected, "{name}"),
                (Err(PublishError::Land(LandError::OpRepeated(got))), Expected::Repeated(expected)) => {
                    assert_eq!(got, expected, "{name}");
                }
                (Err(PublishError::Land(LandError::Oplog(OplogError::BadMove { refname, reason }))), Expected::BadMove) => {
                    assert_eq!((refname.as_str(), reason.as_str()), ("bad-ref", "invalid"), "{name}");
                }
                (Err(PublishError::Land(LandError::Oplog(OplogError::Git(got)))), Expected::Git(expected)) => {
                    assert_eq!(got, expected, "{name}");
                }
                (got, _) => panic!("{name}: unexpected result {got:?}"),
            }
        }));
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
