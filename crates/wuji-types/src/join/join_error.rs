use crate::{GitError, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JoinError {
    Git(GitError),
    OntoMissing(Oid),
    TipMissing(String),
    MergeCommit(Oid),
    RootCommit(Oid),
    EmptyAuthorDate(Oid),
    TipNotReplayed(String),
    PausedOffLine { paused: Oid, tip: Oid },
}
