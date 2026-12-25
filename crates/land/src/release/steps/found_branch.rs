use super::FoundCopy;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundBranch {
    pub role: String,
    pub branch: String,
    pub stores: Vec<FoundCopy>,
}
