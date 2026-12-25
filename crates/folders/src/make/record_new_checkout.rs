use std::path::{Path, PathBuf};

use wuji_api::{FileSystem, GitRepo};
use wuji_types::{CheckoutRecord, FolderError};

use super::new_record_dir::new_record_dir;
use super::write_checkout_record;
use crate::record::CheckoutRead;

pub(crate) fn record_new_checkout<G: GitRepo + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    path: &Path,
    record: CheckoutRecord,
) -> Result<PathBuf, FolderError> {
    let (git_dir, volume) = new_record_dir(git, fs, path)?;
    write_checkout_record(fs, &git_dir, &CheckoutRead { record, volume: Some(volume) })?;
    Ok(git_dir)
}
