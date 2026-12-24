use crate::landing::CommitFilesError;
use wuji_types::HookedCommitRefusal;

#[derive(Debug)]
pub enum HookedCommitFilesCommitError {
    CommitFiles(CommitFilesError),
    Refused(HookedCommitRefusal),
}
