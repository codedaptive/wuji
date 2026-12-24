use crate::landing::LandError;
use wuji_types::{CommitPathsError, Oid};

#[derive(Debug)]
pub enum CommitFilesError {
    NotLanding,
    NotLanded { landed: Oid, integration: Oid },
    FolderOffTip { folder: Option<Oid>, integration: Oid },
    Paths(CommitPathsError),
    Land(LandError),
}
