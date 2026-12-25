use wuji_types::PausedJoin;

use super::PendingMove;

pub(crate) fn finished_by_paused_join(paused: Option<&PausedJoin>, pending: &PendingMove) -> bool {
    paused.is_some_and(|paused| paused.request_tip == pending.new)
}
