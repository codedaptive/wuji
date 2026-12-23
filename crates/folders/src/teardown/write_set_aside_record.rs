use std::path::Path;

use wuji_api::FileSystem;

use super::{encode_set_aside_record, set_aside_file, SetAsideRecord};
use crate::make::FolderError;

pub(crate) fn write_set_aside_record(
    fs: &dyn FileSystem,
    common: &Path,
    name: &str,
    record: &SetAsideRecord,
) -> Result<bool, FolderError> {
    let Some(text) = encode_set_aside_record(record) else {
        return Ok(false);
    };
    let file = set_aside_file(common, name);
    if let Some(dir) = file.parent() {
        fs.create_dir_all(dir).map_err(|source| FolderError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
    }
    fs.write_whole(&file, text.as_bytes()).map_err(|source| FolderError::Io { path: file, source })?;
    Ok(true)
}
