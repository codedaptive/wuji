use crate::{CommitFilesError, HookedCommitRefusal};

#[derive(Debug)]
pub enum HookedCommitFilesCommitError {
    CommitFiles(CommitFilesError),
    Refused(HookedCommitRefusal),
}
