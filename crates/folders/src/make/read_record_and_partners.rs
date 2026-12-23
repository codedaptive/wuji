use std::io::{self, ErrorKind};
use std::path::Path;

use wuji_api::FileSystem;

use super::FolderError;
use crate::record::{decode_record_and_partners, record_path, RecordRead};

pub(crate) fn read_record_and_partners(
    fs: &dyn FileSystem,
    git_dir: &Path,
) -> Result<Option<RecordRead>, FolderError> {
    let path = record_path(git_dir);
    let Some(bytes) = fs.read(&path).map_err(|source| FolderError::Io { path: path.clone(), source })? else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes).map_err(|_| FolderError::Io {
        path: path.clone(),
        source: io::Error::new(ErrorKind::InvalidData, "stream did not contain valid UTF-8"),
    })?;
    match decode_record_and_partners(&text) {
        Ok(read) => Ok(Some(read)),
        Err(error) => Err(FolderError::Record { path, error }),
    }
}
