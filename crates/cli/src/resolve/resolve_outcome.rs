use ::join::JoinAnswer;
use wuji_types::Oid;

use crate::join::PendingMove;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveOutcome {
    pub request_ref: String,
    pub finished_move: Option<PendingMove>,
    pub snapshot_ref: String,
    pub snapshot_written: bool,
    pub snapshot_commit: Oid,
    pub answer: JoinAnswer,
    pub kept_merge: Option<Oid>,
}
