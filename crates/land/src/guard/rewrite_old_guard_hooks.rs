use std::path::PathBuf;

use wuji_api::{FileSystem, GitRepo};
use wuji_types::GuardError;

use super::rewrite_old_hooks_in::rewrite_old_hooks_in;

pub fn rewrite_old_guard_hooks<G: ?Sized + GitRepo>(git: &G, fs: &dyn FileSystem) -> Result<Vec<PathBuf>, GuardError> {
    rewrite_old_hooks_in(fs, &git.hooks_path().map_err(GuardError::Git)?)
}
