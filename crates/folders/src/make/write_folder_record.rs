use std::path::Path;

use wuji_api::FileSystem;

use wuji_types::FolderError;
use super::write_record_text::write_record_text;
use crate::record::{encode_record_and_partners, RecordRead};

pub(crate) fn write_folder_record(fs: &dyn FileSystem, git_dir: &Path, read: &RecordRead) -> Result<(), FolderError> {
    write_record_text(fs, git_dir, &encode_record_and_partners(read))
}
