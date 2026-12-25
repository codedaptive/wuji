//! The folder move a request's last mover left: the request branch stands at the move's new tip; the folder stands at
//! the old tip if a kill or a refusal stopped the move, or already at the new (for an absorb and its undo, the folder's
//! index alone). The last mover is a join rebase, a joined partner request, an undo, an absorb or a folder keep.
//! A bare type; find_pending_move_tests exercises it.

use wuji_types::Oid;

use super::MoveCause;

/// `request_ref` is the full ref name; `old` and `new` are the tips of the move of op `op_id`: for cause Rebase the
/// join-rebase or join-zone-request op's old and new (the request ref's), for cause Undo the undo op's (the rebased
/// tip back to the tip before the rebase), for cause Absorb the absorb op's (the tip before the absorb to its new
/// tip), for cause UndoAbsorb the undo op's (the absorb's tip back to the tip before it), for cause Keep the
/// folder-keep op's (the request's tip before the keep to the kept attempt's tip).
/// `folder_tree` is the tree a join-rebase op recorded under "folder_tree": after a resolve, the tree
/// holding the resolution that the folder moves from. None when the op carries none, as a plain join's rebase
/// and a join-zone-request do, and always None for an undo's move, an absorb's, an undo's of an absorb and a folder
/// keep's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingMove {
    pub request_ref: String,
    pub old: Oid,
    pub new: Oid,
    pub op_id: String,
    pub folder_tree: Option<Oid>,
    pub cause: MoveCause,
}
