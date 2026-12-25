use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::FolderError;

use crate::record::record_path;

pub(crate) fn write_record_text(fs: &dyn FileSystem, git_dir: &Path, text: &str) -> Result<(), FolderError> {
    let path = record_path(git_dir);
    let temp = path.with_extension("json.tmp");
    fs.write_whole(&temp, format!("{text}\n").as_bytes())
        .map_err(|source| FolderError::Io { path: temp.clone(), source })?;
    fs.rename(&temp, &path).map_err(|source| FolderError::Io { path, source })
}
