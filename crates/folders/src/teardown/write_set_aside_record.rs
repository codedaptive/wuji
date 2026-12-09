//! write_set_aside_record: writes a set-aside file before its folder is renamed (SPEC-folders WO-folders-8 "Set
//! aside").
//! No unit test: it writes files. encode_set_aside_record_tests covers the text; the set-aside ZITs in tests/folders/
//! cover the file written and read back.

use std::path::Path;

use super::{encode_set_aside_record, set_aside_file, SetAsideRecord};
use crate::make::FolderError;

/// Writes `record` to set_aside_file(`common`, `name`), making `<common>/wuji/set-aside/` first. Ok(false), with
/// nothing written, when encode_set_aside_record answers None (a value it cannot write); a file system failure is Io
/// naming the folder or file.
pub(crate) fn write_set_aside_record(common: &Path, name: &str, record: &SetAsideRecord) -> Result<bool, FolderError> {
    let Some(text) = encode_set_aside_record(record) else {
        return Ok(false);
    };
    let file = set_aside_file(common, name);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|source| FolderError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
    }
    std::fs::write(&file, text).map_err(|source| FolderError::Io { path: file, source })?;
    Ok(true)
}
