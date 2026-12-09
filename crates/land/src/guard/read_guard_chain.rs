//! read_guard_chain: the chain guard.json records. It runs git and reads a file, so it has no unit test;
//! tests/guard_zit/chain.rs reads it after installs with and without a chain.

use gitio::Git;

use super::read_guard_file::read_guard_file;
use super::GuardError;

/// guard.json's "chain" as written: None when there is no guard.json or it has no chain; BadConfig as
/// read_guard_config refuses.
pub fn read_guard_chain(git: &Git) -> Result<Option<String>, GuardError> {
    Ok(read_guard_file(git)?.and_then(|(_, chain)| chain))
}
