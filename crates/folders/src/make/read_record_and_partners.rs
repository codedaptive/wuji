use std::path::Path;

use wuji_api::FileSystem;

use wuji_types::FolderError;
use super::read_record_text::read_record_text;
use crate::record::{decode_record_and_partners, names_checkout, RecordRead};

pub(crate) fn read_record_and_partners(
    fs: &dyn FileSystem,
    git_dir: &Path,
) -> Result<Option<RecordRead>, FolderError> {
    let Some((path, text)) = read_record_text(fs, git_dir)? else {
        return Ok(None);
    };
    if names_checkout(&text) {
        return Ok(None);
    }
    match decode_record_and_partners(&text) {
        Ok(read) => Ok(Some(read)),
        Err(error) => Err(FolderError::Record { path, error }),
    }
}
