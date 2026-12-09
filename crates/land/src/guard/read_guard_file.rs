//! read_guard_file: guard.json's branches and chain, as written. It runs git and reads a file, so it has no unit test.
//! tests/land_rit/guard_codec.rs reaches it through read_guard_config for present files and the BadConfig refusals,
//! each naming the path; tests/land_rit/guard_installation.rs for a missing guard.json giving Ok(None) and a config
//! with a missing key refused; tests/guard_zit/chain.rs for a chain through read_guard_chain.

use gitio::Git;

use super::guard_config_path::guard_config_path;
use super::guard_file::GuardFile;
use super::parse_guard_config::parse_guard_config;
use super::read_optional::read_optional;
use super::GuardError;

/// guard.json under `git`'s common dir: None when the guard is not installed; BadConfig naming the file when its
/// text is not UTF-8 or not a guard config.
pub(crate) fn read_guard_file(git: &Git) -> Result<Option<GuardFile>, GuardError> {
    let path = guard_config_path(&git.common_dir().map_err(GuardError::Git)?);
    let Some(bytes) = read_optional(&path)? else {
        return Ok(None);
    };
    let parsed = String::from_utf8(bytes)
        .map_err(|e| format!("it is not UTF-8: {e}"))
        .and_then(|text| parse_guard_config(&text));
    parsed.map(Some).map_err(|why| GuardError::BadConfig { path, why })
}
