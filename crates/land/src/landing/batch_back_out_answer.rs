use wuji_types::ChangeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BatchBackOutAnswer {
    BackedOut { change_id: ChangeId, change_ids: Vec<ChangeId> },
    NothingToBackOut,
}
