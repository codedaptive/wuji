use crate::{MappedCommit, ReplayResult};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MappedReplay {
    pub result: ReplayResult,
    pub mapped: Vec<MappedCommit>,
}
