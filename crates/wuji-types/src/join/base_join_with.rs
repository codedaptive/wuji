use crate::AsZone;
use crate::BaseJoinAnswer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BaseJoinWith {
    pub answer: BaseJoinAnswer,
    pub as_zone: Vec<AsZone>,
}
