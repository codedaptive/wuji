use wuji_api::{GitFolder, GitRepo};

use super::check_free_to_make::check_free_to_make;
use super::{existing_folder, repeat_decision, FolderSetup, Repeat};
use wuji_types::{FolderError, FolderRecord};

pub(crate) fn check_before_make<G: GitRepo + GitFolder + ?Sized>(
    setup: &FolderSetup<'_, G>,
    wanted: &FolderRecord,
    branch: &str,
) -> Result<Option<FolderRecord>, FolderError> {
    if let Some(existing) = existing_folder(setup.git, setup.fs, &setup.path)? {
        return match repeat_decision(wanted, &existing) {
            Repeat::Same => Ok(Some(existing)),
            Repeat::Different => Err(FolderError::DifferentFolder {
                path: setup.path.clone(),
                existing,
            }),
        };
    }
    check_free_to_make(setup, branch)?;
    Ok(None)
}
