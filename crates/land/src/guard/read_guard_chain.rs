use wuji_api::{FileSystem, GitRepo};
use wuji_types::GuardError;

use super::read_guard_file::read_guard_file;

pub fn read_guard_chain<G: ?Sized + GitRepo>(git: &G, fs: &dyn FileSystem) -> Result<Option<String>, GuardError> {
    Ok(read_guard_file(git, fs)?.and_then(|file| file.chain))
}
