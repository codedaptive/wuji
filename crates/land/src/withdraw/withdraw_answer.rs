use wuji_types::{ChangeId, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WithdrawAnswer {
    Withdrawn { commit: Oid, change_id: Option<ChangeId> },
    Absent,
}
