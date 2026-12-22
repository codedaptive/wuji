use std::path::{Path, PathBuf};

use gitio::Git;

use super::write_folder_lock::write_folder_lock;
use super::{write_folder_record, FolderError};
use crate::presence::volume_of;
use crate::record::{FolderRecord, RecordRead, RequestPartner};

pub(crate) fn record_new_folder(
    git: &Git,
    path: &Path,
    record: &FolderRecord,
    partners: &[RequestPartner],
) -> Result<PathBuf, FolderError> {
    let git_dir = git.git_dir(path).map_err(FolderError::Git)?;
    let volume = volume_of(path).map_err(|source| FolderError::Io { path: path.to_path_buf(), source })?;
    write_folder_lock(&git_dir)?;
    let read = RecordRead { record: record.clone(), volume: Some(volume), partners: partners.to_vec(), merge: None };
    write_folder_record(&git_dir, &read)?;
    Ok(git_dir)
}
