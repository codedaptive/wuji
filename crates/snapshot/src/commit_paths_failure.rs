use crate::CommitPathsError;

#[derive(Debug)]
pub enum CommitPathsFailure {
    Paths(CommitPathsError),
    HookRefused(wuji_types::HookedCommitRefusal),
}
