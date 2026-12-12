use crate::args::GuardSub;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardArgs {
    pub command: GuardSub,
    pub chain: Option<String>,
    pub protect: Option<Vec<String>>,
}
