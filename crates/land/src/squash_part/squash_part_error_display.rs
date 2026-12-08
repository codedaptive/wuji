//! Display for SquashPartError: an inner SquashError reads as SquashError's own text, the words squash gives; the
//! hook's Refused and Unreadable, which have no text of their own in land, say why and then what to do; the op
//! refusals name both refs the op moves and say nothing was moved.

use crate::squash::HookedCommitSquashError;
use crate::squash_part::SquashPartError;
use oplog::OpRecord;
use std::fmt;

impl fmt::Display for SquashPartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SquashPartError::Squash(HookedCommitSquashError::Squash(e)) => write!(f, "{e}"),
            SquashPartError::Squash(HookedCommitSquashError::Refused(refusal)) => write!(
                f,
                "the {} hook refused the squash commit (exit {}), so nothing was moved; next: fix what the hook \
                 reports, then squash again: {}",
                refusal.hook, refusal.code, refusal.output
            ),
            SquashPartError::Squash(HookedCommitSquashError::Unreadable { part, message }) => write!(
                f,
                "the message the commit hooks left does not read back as this squash ({part}), so nothing was \
                 moved; next: make the commit-msg hook keep the Wuji trailers and request lines, then squash \
                 again: {message}"
            ),
            SquashPartError::State(e) => write!(f, "squash part: {e}"),
            SquashPartError::Join(e) => write!(f, "squash part replay: {e}"),
            SquashPartError::OpFailed(record) => write!(
                f,
                "op {} (key {}) failed: {} was not at the commit read, so nothing was moved; run again to read them \
                 afresh",
                record.op_id,
                record.key,
                both_refs(record, " or ")
            ),
            SquashPartError::OpRepeated(record) => write!(
                f,
                "op key {} is already done in the op log, so this attempt moved neither {}; run again",
                record.key,
                both_refs(record, " nor ")
            ),
        }
    }
}

/// The refs of the op's first two moves, the squash ref then the zone branch, joined by `joiner`.
fn both_refs(record: &OpRecord, joiner: &str) -> String {
    record.moves.iter().take(2).map(|m| m.refname.as_str()).collect::<Vec<_>>().join(joiner)
}
