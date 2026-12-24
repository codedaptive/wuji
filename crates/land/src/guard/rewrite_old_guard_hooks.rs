use std::path::PathBuf;

use wuji_api::{FileSystem, GitRepo};

use super::rewrite_old_hooks_in::rewrite_old_hooks_in;
use super::GuardError;

pub fn rewrite_old_guard_hooks<G: ?Sized + GitRepo>(git: &G, fs: &dyn FileSystem) -> Result<Vec<PathBuf>, GuardError> {
    rewrite_old_hooks_in(fs, &git.hooks_path().map_err(GuardError::Git)?)
}
