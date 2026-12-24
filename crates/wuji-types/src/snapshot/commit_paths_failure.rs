use crate::CommitPathsError;

#[derive(Debug)]
pub enum CommitPathsFailure {
    Paths(CommitPathsError),
    HookRefused(crate::HookedCommitRefusal),
}
