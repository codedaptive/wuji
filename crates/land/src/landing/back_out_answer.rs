use wuji_types::ChangeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackOutAnswer {
    BackedOut { change_id: ChangeId },
    NothingToBackOut,
}
