use ::join::PausedJoin;
use wuji_types::Oid;

use super::PendingMove;

pub(crate) fn index_back_tree<'a>(pending: &'a PendingMove, paused: Option<&PausedJoin>) -> Option<&'a Oid> {
    match paused {
        Some(_) => None,
        None => pending.folder_tree.as_ref(),
    }
}
