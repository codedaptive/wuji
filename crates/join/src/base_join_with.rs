use crate::as_zone::AsZone;
use crate::base_join_answer::BaseJoinAnswer;

/// The join's answer, and each request partner read as its zone's tip, in the order the partners were named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BaseJoinWith {
    pub answer: BaseJoinAnswer,
    pub as_zone: Vec<AsZone>,
}
