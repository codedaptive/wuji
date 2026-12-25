use std::path::Path;

use wuji_api::FileSystem;

use super::{needs_path, parse_need_log};
use wuji_types::{FolderError, NeedLog};

pub(crate) fn read_need_log(fs: &dyn FileSystem, common: &Path) -> Result<NeedLog, FolderError> {
    let path = needs_path(common);
    match fs.read(&path) {
        Ok(Some(bytes)) => Ok(parse_need_log(&String::from_utf8_lossy(&bytes))),
        Ok(None) => Ok(NeedLog::default()),
        Err(source) => Err(FolderError::Io { path, source }),
    }
}
