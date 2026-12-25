use std::path::Path;

use wuji_api::{GitFolder, GitRefs};

use crate::attempts::attempts_left;
use wuji_types::FolderError;

pub(crate) fn attempts_refusal<G: GitRefs + GitFolder + ?Sized>(git: &G, folder: &Path, zone: &str, request: &str) -> Result<(), FolderError> {
    let attempts = attempts_left(git, zone, request)?;
    if attempts.is_empty() {
        return Ok(());
    }
    Err(FolderError::AttemptsRemain {
        path: folder.to_path_buf(),
        attempts,
    })
}
