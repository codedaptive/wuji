use crate::{CommitPathsError, LandError, Oid};

#[derive(Debug)]
pub enum CommitFilesError {
    NotLanding,
    NotLanded { landed: Oid, integration: Oid },
    FolderOffTip { folder: Option<Oid>, integration: Oid },
    Paths(CommitPathsError),
    Land(LandError),
}
