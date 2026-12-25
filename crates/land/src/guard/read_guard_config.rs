use wuji_api::{FileSystem, GitRepo};
use wuji_types::{GuardError, LandRefs};

use super::read_guard_file::read_guard_file;

pub fn read_guard_config<G: ?Sized + GitRepo>(git: &G, fs: &dyn FileSystem) -> Result<Option<LandRefs>, GuardError> {
    Ok(read_guard_file(git, fs)?.map(|file| file.refs))
}
