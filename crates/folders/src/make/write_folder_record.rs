use std::path::Path;

use wuji_api::FileSystem;

use wuji_types::FolderError;
use crate::record::{encode_record_and_partners, record_path, RecordRead};

pub(crate) fn write_folder_record(fs: &dyn FileSystem, git_dir: &Path, read: &RecordRead) -> Result<(), FolderError> {
    let path = record_path(git_dir);
    let temp = path.with_extension("json.tmp");
    fs.write_whole(&temp, format!("{}\n", encode_record_and_partners(read)).as_bytes())
        .map_err(|source| FolderError::Io { path: temp.clone(), source })?;
    fs.rename(&temp, &path).map_err(|source| FolderError::Io { path, source })
}
