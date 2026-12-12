use gitio::Git;

use super::read_guard_file::read_guard_file;
use super::GuardError;
use crate::LandRefs;

pub fn read_guard_config(git: &Git) -> Result<Option<LandRefs>, GuardError> {
    Ok(read_guard_file(git)?.map(|file| file.refs))
}
