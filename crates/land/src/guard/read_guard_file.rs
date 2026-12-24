use wuji_api::{FileSystem, GitRepo};

use super::guard_config_path::guard_config_path;
use super::guard_file::GuardFile;
use super::parse_guard_config::parse_guard_config;
use super::GuardError;

pub fn read_guard_file<G: ?Sized + GitRepo>(git: &G, fs: &dyn FileSystem) -> Result<Option<GuardFile>, GuardError> {
    let path = guard_config_path(&git.common_dir().map_err(GuardError::Git)?);
    let bytes = match fs.read(&path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Ok(None),
        Err(error) => return Err(GuardError::Io { path, error }),
    };
    let parsed = String::from_utf8(bytes)
        .map_err(|e| format!("it is not UTF-8: {e}"))
        .and_then(|text| parse_guard_config(&text));
    parsed.map(Some).map_err(|why| GuardError::BadConfig { path, why })
}
