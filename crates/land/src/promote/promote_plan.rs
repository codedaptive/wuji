#[derive(Debug, PartialEq, Eq)]
pub(super) struct PromotePlan {
    pub push: bool,
    pub move_local: bool,
}
