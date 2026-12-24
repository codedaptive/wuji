use wuji_types::ChangeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchMember {
    pub change_id: ChangeId,
    pub zone: String,
}
