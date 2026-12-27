use land::BranchState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BranchView {
    pub name: String,
    pub state: BranchState,
    pub id: Option<String>,
}
