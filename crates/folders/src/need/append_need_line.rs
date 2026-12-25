use std::path::Path;

use wuji_api::FileSystem;

use super::{encode_need_line, needs_path};
use wuji_types::{FolderError, NeedRecord};

pub(crate) fn append_need_line(fs: &dyn FileSystem, common: &Path, r: &NeedRecord) -> Result<(), FolderError> {
    let path = needs_path(common);
    fs.append_line(&path, encode_need_line(r).as_bytes())
        .map_err(|source| FolderError::Io { path, source })
}
