use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::FolderError;

use super::{checkout_refusal, not_a_folder, read_checkout_read, read_record_and_partners};
use crate::record::RecordRead;

pub(crate) fn required_record(
    fs: &dyn FileSystem, git_dir: &Path, folder: &Path,
) -> Result<RecordRead, FolderError> {
    if let Some(read) = read_record_and_partners(fs, git_dir)? {
        return Ok(read);
    }
    if read_checkout_read(fs, git_dir)?.is_some() {
        return Err(checkout_refusal(folder));
    }
    Err(not_a_folder(folder, "a worktree with no Wuji folder record"))
}
