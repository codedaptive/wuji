use wuji_types::Oid;

use crate::store::RefMove;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveryDecision {
    Done,
    Failed(Vec<(RefMove, Option<Oid>)>),
    Mixed(Vec<(RefMove, Option<Oid>)>),
}
