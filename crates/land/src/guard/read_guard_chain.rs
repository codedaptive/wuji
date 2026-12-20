use gitio::Git;

use super::read_guard_file::read_guard_file;
use super::GuardError;

pub fn read_guard_chain(git: &Git) -> Result<Option<String>, GuardError> {
    Ok(read_guard_file(git)?.and_then(|file| file.chain))
}
