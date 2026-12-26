use wuji_types::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckoutJoinFacts {
    pub parent_tip: Oid,
    pub branch_tip: Oid,
    pub folder_tree: Oid,
    pub branch_tree: Oid,
    pub base_tree: Oid,
    pub parent_in_branch: bool,
    pub commits_since_base: bool,
}
