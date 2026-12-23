use std::path::Path;

use wuji_api::{FileSystem, GitFolder};

use super::{count_unsaved, UnsavedOrSkipped};
use crate::make::FolderError;
use crate::presence::{presence_at, Presence};

pub fn folder_unsaved<G: ?Sized + GitFolder>(
    git: &G, fs: &dyn FileSystem, folder: &Path, volume: Option<u64>,
) -> Result<UnsavedOrSkipped, FolderError> {
    let presence = presence_at(fs, folder, volume);
    if presence != Presence::Present {
        return Ok(UnsavedOrSkipped::Skipped(presence));
    }
    match git.status_paths(folder) {
        Ok(paths) => Ok(UnsavedOrSkipped::Counts(count_unsaved(&paths))),
        Err(error) => match presence_at(fs, folder, volume) {
            Presence::Present => Err(FolderError::Git(error)),
            other => Ok(UnsavedOrSkipped::Skipped(other)),
        },
    }
}
