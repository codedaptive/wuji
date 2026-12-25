use std::path::{Path, PathBuf};

use wuji_api::{FileSystem, GitRepo};

use super::new_record_dir::new_record_dir;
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
    let (git_dir, volume) = new_record_dir(git, fs, path)?;
    let read = RecordRead { record: record.clone(), volume: Some(volume), partners: partners.to_vec(), merge: None };
    write_folder_record(fs, &git_dir, &read)?;
    Ok(git_dir)
}
