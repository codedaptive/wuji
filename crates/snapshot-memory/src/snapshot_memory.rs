use crate::CommitPathsCall;
use std::cell::RefCell;
use std::collections::VecDeque;
use wuji_types::{CommitPathsFailure, CommitPathsOutcome};

#[derive(Default)]
pub struct SnapshotMemory {
    pub(crate) answers: RefCell<VecDeque<Result<CommitPathsOutcome, CommitPathsFailure>>>,
    pub(crate) calls: RefCell<Vec<CommitPathsCall>>,
}
