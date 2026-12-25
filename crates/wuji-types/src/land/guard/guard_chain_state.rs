#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardChainState {
    pub chain: Option<String>,
    pub unrun: Vec<String>,
}
