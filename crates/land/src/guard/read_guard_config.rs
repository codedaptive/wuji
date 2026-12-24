use wuji_api::{FileSystem, GitRepo};

use super::read_guard_file::read_guard_file;
use super::GuardError;
use crate::LandRefs;

pub fn read_guard_config<G: ?Sized + GitRepo>(git: &G, fs: &dyn FileSystem) -> Result<Option<LandRefs>, GuardError> {
    Ok(read_guard_file(git, fs)?.map(|file| file.refs))
}
