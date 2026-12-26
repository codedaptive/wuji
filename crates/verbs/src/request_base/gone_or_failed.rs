use std::path::Path;
use wuji_api::FileSystem;

use super::BaseReadError;

pub fn gone_or_failed(fs: &dyn FileSystem, folder: &Path, why: String) -> BaseReadError {
    match fs.entry(folder) {
        Ok(None) => BaseReadError::Gone,
        _ => BaseReadError::Failed(why),
    }
}
