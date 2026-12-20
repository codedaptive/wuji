use gitio::Git;

use super::guard_config_path::guard_config_path;
use super::guard_file::GuardFile;
use super::parse_guard_config::parse_guard_config;
use super::read_optional::read_optional;
use super::GuardError;

pub fn read_guard_file(git: &Git) -> Result<Option<GuardFile>, GuardError> {
    let path = guard_config_path(&git.common_dir().map_err(GuardError::Git)?);
    let Some(bytes) = read_optional(&path)? else {
        return Ok(None);
    };
    let parsed = String::from_utf8(bytes)
        .map_err(|e| format!("it is not UTF-8: {e}"))
        .and_then(|text| parse_guard_config(&text));
    parsed.map(Some).map_err(|why| GuardError::BadConfig { path, why })
}
