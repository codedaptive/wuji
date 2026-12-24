// codechi:test zut
use super::SquashRequestError;
use crate::squash::{HookedCommitSquashError, SquashError};
use wuji_types::Oid;
use wuji_types::{OpPhase, OpRecord, OpResult, RefMove};

fn record(phase: OpPhase, result: OpResult) -> OpRecord {
    OpRecord {
        op_id: "op-7".to_string(),
        key: "land-squash-request:refs/wuji/request-squash/land/docs:none:1111111111111111111111111111111111111111:op-7"
            .to_string(),
        kind: "land-squash-request".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 5,
        phase,
        moves: vec![RefMove {
            refname: "refs/wuji/request-squash/land/docs".to_string(),
            old: None,
            new: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
        }],
        result: Some(result),
    }
}

#[test]
fn squash_request_error_from_hooked() {
    let done = record(OpPhase::Done, OpResult::Moved);
    let stale = record(
        OpPhase::Failed,
        OpResult::Stale { refname: "refs/wuji/request-squash/land/docs".to_string(), actual: None },
    );
    let repeated = SquashRequestError::from(HookedCommitSquashError::Squash(SquashError::OpRepeated(done.clone())));
    assert!(matches!(repeated, SquashRequestError::OpRepeated(got) if got == done));
    let failed = SquashRequestError::from(HookedCommitSquashError::Squash(SquashError::OpFailed(stale.clone())));
    assert!(matches!(failed, SquashRequestError::OpFailed(got) if got == stale));
    let missing = SquashRequestError::from(HookedCommitSquashError::Squash(SquashError::RefMissing {
        refname: "refs/heads/main".to_string(),
    }));
    assert!(matches!(
        missing,
        SquashRequestError::Squash(HookedCommitSquashError::Squash(SquashError::RefMissing { refname }))
            if refname == "refs/heads/main"
    ));
    let unreadable = SquashRequestError::from(HookedCommitSquashError::Unreadable {
        part: "requests".to_string(),
        message: "m".to_string(),
    });
    assert!(matches!(
        unreadable,
        SquashRequestError::Squash(HookedCommitSquashError::Unreadable { part, message })
            if part == "requests" && message == "m"
    ));
}
