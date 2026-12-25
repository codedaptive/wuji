use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::FolderError;

use super::read_record_text::read_record_text;
use crate::record::{decode_checkout_record, names_checkout, CheckoutRead};

pub(crate) fn read_checkout_read(fs: &dyn FileSystem, git_dir: &Path) -> Result<Option<CheckoutRead>, FolderError> {
    match read_record_text(fs, git_dir)? {
        Some((path, text)) if names_checkout(&text) => {
            decode_checkout_record(&text).map(Some).map_err(|error| FolderError::Record { path, error })
        }
        _ => Ok(None),
    }
}
