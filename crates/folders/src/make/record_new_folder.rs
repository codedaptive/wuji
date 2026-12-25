use std::path::{Path, PathBuf};

use wuji_api::{FileSystem, GitRepo};

use super::write_folder_lock::write_folder_lock;
use super::write_folder_record;
use wuji_types::{FolderError, FolderRecord, RequestPartner};
use crate::record::RecordRead;

pub(crate) fn record_new_folder<G: GitRepo + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    path: &Path,
    record: &FolderRecord,
    partners: &[RequestPartner],
) -> Result<PathBuf, FolderError> {
    let git_dir = git.git_dir(path).map_err(FolderError::Git)?;
    let volume = fs.volume_of(path).map_err(|source| FolderError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    write_folder_lock(fs, &git_dir)?;
    let read = RecordRead { record: record.clone(), volume: Some(volume), partners: partners.to_vec(), merge: None };
    write_folder_record(fs, &git_dir, &read)?;
    Ok(git_dir)
}
