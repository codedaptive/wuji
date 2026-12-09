//! What left a request's folder move pending: a join rebase, a joined partner request, an undo of a plain join
//! rebase that put the branch back, an absorb, an undo of an absorb, or a folder keep. An undo of a resolve's final
//! join step leaves no pending move.
//! A bare type; find_pending_move_tests, find_pending_move_keep_tests and finished_move_part_tests exercise it.

/// Rebase: a join-rebase op moved the request branch to its rebased tip (join and resolve write it), or a
/// join-zone-request op moved it to the joined commit (join writes it). Undo: an undo
/// op reversed a plain join rebase, not a resolve step (is_resolve_step), and put the branch back at the tip before
/// it.
/// Absorb: an absorb op moved the request branch to its new tip without touching the folder's files, so only the
/// folder's index follows. UndoAbsorb: an undo op reversed an absorb and put the branch back; again only the index
/// follows.
/// Keep: a folder-keep op (`ccwuji folder keep <attempt>`) moved the request branch to attempt `attempt`'s tip and
/// deleted the attempt branches; the folder follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveCause {
    Rebase,
    Undo,
    Absorb,
    UndoAbsorb,
    Keep { attempt: u32 },
}
