use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::FolderError;

use super::write_record_text::write_record_text;
use crate::record::{encode_checkout_record, CheckoutRead};

pub(crate) fn write_checkout_record(
    fs: &dyn FileSystem,
    git_dir: &Path,
    read: &CheckoutRead,
) -> Result<(), FolderError> {
    write_record_text(fs, git_dir, &encode_checkout_record(read))
}
