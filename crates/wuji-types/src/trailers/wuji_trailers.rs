use crate::ChangeId;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WujiTrailers {
    pub change_id: Option<ChangeId>,
    pub request: Option<String>,
    pub zone: Option<String>,
}
