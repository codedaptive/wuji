use super::{OpPhase, OpResult};
use crate::RefMove;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpRecord {
    pub op_id: String,
    pub key: String,
    pub kind: String,
    pub actor: String,
    pub reason: String,
    pub at: u64,
    pub phase: OpPhase,
    pub moves: Vec<RefMove>,
    pub result: Option<OpResult>,
}
