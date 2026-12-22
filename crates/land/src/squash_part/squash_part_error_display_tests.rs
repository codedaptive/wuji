// codechi:test rit
//! Display for SquashPartError, as literal text: the op refusals name the op and both refs it moves and say nothing
//! moved; an inner SquashError reads as SquashError's own text; Unreadable says why, then what to do. The State and
//! Join arms embed another error's text and have no case here.

use super::SquashPartError;
use crate::squash::{HookedCommitSquashError, SquashError};
use gitio::Oid;
use oplog::{OpPhase, OpRecord, OpResult, RefMove};

fn record(phase: OpPhase) -> OpRecord {
    let a = Oid::parse("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa").unwrap();
    let b = Oid::parse("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb").unwrap();
    OpRecord {
        op_id: "op-7".to_string(),
        key: "land-squash-part:k".to_string(),
        kind: "land-squash-part".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 9,
        phase,
        moves: vec![
            RefMove { refname: "refs/wuji/squash/land".to_string(), old: None, new: a.clone() },
            RefMove { refname: "refs/heads/zone/land".to_string(), old: Some(a), new: b.clone() },
            RefMove { refname: "refs/wuji/replayed/land/x".to_string(), old: None, new: b },
        ],
        result: Some(OpResult::Moved),
    }
}

#[test]
fn op_refusals_name_both_refs_and_say_nothing_moved() {
    let rows = [
        (
            SquashPartError::OpFailed(record(OpPhase::Failed)),
            "op op-7 (key land-squash-part:k) failed: refs/wuji/squash/land or refs/heads/zone/land was not at the \
             commit read, so nothing was moved; run again to read them afresh",
        ),
        (
            SquashPartError::OpRepeated(record(OpPhase::Done)),
            "op key land-squash-part:k is already done in the op log, so this attempt moved neither \
             refs/wuji/squash/land nor refs/heads/zone/land; run again",
        ),
        (
            SquashPartError::Squash(HookedCommitSquashError::Squash(SquashError::RefMissing {
                refname: "refs/heads/zone/land".to_string(),
            })),
            "ref refs/heads/zone/land does not exist; no commit was written and no ref was moved",
        ),
        (
            SquashPartError::Squash(HookedCommitSquashError::Unreadable {
                part: "Wuji-Zone".to_string(),
                message: "m".to_string(),
            }),
            "the message the commit hooks left does not read back as this squash (Wuji-Zone), so nothing was \
             moved; next: make the commit-msg hook keep the Wuji trailers and request lines, then squash again: m",
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "{error:?}");
    }
}
