use wuji_api::{FileSystem, GitRepo};

use super::read_guard_file::read_guard_file;
use super::GuardError;

pub fn read_guard_chain<G: ?Sized + GitRepo>(git: &G, fs: &dyn FileSystem) -> Result<Option<String>, GuardError> {
    Ok(read_guard_file(git, fs)?.and_then(|file| file.chain))
}
