// codechi:test zut
use super::SquashRequestError;
use crate::squash::{HookedCommitSquashError, SquashError};
use wuji_types::Oid;
use wuji_types::{OpPhase, OpRecord, OpResult, RefMove};

fn record(phase: OpPhase) -> OpRecord {
    let a = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    OpRecord {
        op_id: "op-7".to_string(),
        key: "land-squash-request:k".to_string(),
        kind: "land-squash-request".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 9,
        phase,
        moves: vec![RefMove { refname: "refs/wuji/request-squash/land/docs".to_string(), old: None, new: a }],
        result: Some(OpResult::Moved),
    }
}

#[test]
fn squash_request_error_texts() {
    let rows = [
        (
            SquashRequestError::OpFailed(record(OpPhase::Failed)),
            "op op-7 (key land-squash-request:k) failed: refs/wuji/request-squash/land/docs was not at the commit \
             read, so nothing was moved; run again to read it afresh",
        ),
        (
            SquashRequestError::OpRepeated(record(OpPhase::Done)),
            "op key land-squash-request:k is already done in the op log, so this attempt did not move \
             refs/wuji/request-squash/land/docs; run again",
        ),
        (
            SquashRequestError::Squash(HookedCommitSquashError::Squash(SquashError::RefMissing {
                refname: "refs/heads/zone/land".to_string(),
            })),
            "ref refs/heads/zone/land does not exist; no commit was written and no ref was moved",
        ),
        (
            SquashRequestError::Squash(HookedCommitSquashError::Unreadable {
                part: "Wuji-Squash-Request".to_string(),
                message: "m".to_string(),
            }),
            "the message the commit hooks left does not read back as this request squash (Wuji-Squash-Request), so \
             nothing was moved; next: make the commit-msg hook keep the Wuji trailers and request lines, then squash \
             the request again: m",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "{error:?}");
    }
}
