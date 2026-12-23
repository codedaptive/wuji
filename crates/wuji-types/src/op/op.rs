use crate::RefMove;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Op {
    pub op_id: String,
    pub key: String,
    pub kind: String,
    pub actor: String,
    pub reason: String,
    pub at: u64,
    pub moves: Vec<RefMove>,
}
