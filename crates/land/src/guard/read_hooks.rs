use std::path::{Path, PathBuf};

use wuji_api::FileSystem;

use super::guard_hook_names::GUARD_HOOK_NAMES;
use super::read_hook::read_hook;
use super::{GuardError, HookState};

pub(crate) fn read_hooks(fs: &dyn FileSystem, hooks_dir: &Path) -> Result<[(PathBuf, HookState); 2], GuardError> {
    Ok([read_hook(fs, hooks_dir, GUARD_HOOK_NAMES[0])?, read_hook(fs, hooks_dir, GUARD_HOOK_NAMES[1])?])
}
