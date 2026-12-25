use super::FoundBranch;
use crate::release::policy::LineVersion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundLine {
    pub version: LineVersion,
    pub branches: Vec<FoundBranch>,
    pub whole: bool,
}
