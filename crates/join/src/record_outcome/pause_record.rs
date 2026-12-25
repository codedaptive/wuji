use crate::join_state::JoinState;
use wuji_types::Oid;

pub(crate) struct PauseRecord {
    pub(crate) state: JoinState,
    pub(crate) resolved_tree: Oid,
    pub(crate) next: JoinState,
    pub(crate) not_replayed: Vec<Oid>,
}
