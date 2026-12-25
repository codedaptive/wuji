use wuji_types::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckoutStatus {
    pub branch: String,
    pub parent: String,
    pub base: Oid,
    pub parent_tip: Oid,
    pub commits_above_base: usize,
}
