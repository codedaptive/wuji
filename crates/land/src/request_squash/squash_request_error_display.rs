use crate::request_squash::SquashRequestError;
use crate::squash::HookedCommitSquashError;
use std::fmt;
use wuji_types::OpRecord;

impl fmt::Display for SquashRequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SquashRequestError::Squash(HookedCommitSquashError::Squash(e)) => write!(f, "{e}"),
            SquashRequestError::Squash(HookedCommitSquashError::Refused(refusal)) => write!(
                f,
                "the {} hook refused the request squash commit (exit {}), so nothing was moved; next: fix what the \
                 hook reports, then squash the request again: {}",
                refusal.hook, refusal.code, refusal.output
            ),
            SquashRequestError::Squash(HookedCommitSquashError::Unreadable { part, message }) => write!(
                f,
                "the message the commit hooks left does not read back as this request squash ({part}), so nothing \
                 was moved; next: make the commit-msg hook keep the Wuji trailers and request lines, then squash the \
                 request again: {message}"
            ),
            SquashRequestError::State(e) => write!(f, "squash request: {e}"),
            SquashRequestError::Join(e) => write!(f, "squash request replay: {e}"),
            SquashRequestError::OpFailed(record) => write!(
                f,
                "op {} (key {}) failed: {} was not at the commit read, so nothing was moved; run again to read it \
                 afresh",
                record.op_id,
                record.key,
                moved_refs(record)
            ),
            SquashRequestError::OpRepeated(record) => write!(
                f,
                "op key {} is already done in the op log, so this attempt did not move {}; run again",
                record.key,
                moved_refs(record)
            ),
        }
    }
}

fn moved_refs(record: &OpRecord) -> String {
    record.moves.iter().map(|m| m.refname.as_str()).collect::<Vec<_>>().join(", ")
}
