use std::path::{Path, PathBuf};

use wuji_api::FileSystem;
use wuji_types::{GuardError, HookState};

use super::classify_hook::classify_hook;
use super::read_optional::read_optional;

pub(crate) fn read_hook(fs: &dyn FileSystem, hooks_dir: &Path, name: &str) -> Result<(PathBuf, HookState), GuardError> {
    let path = hooks_dir.join(name);
    let state = classify_hook(name, read_optional(fs, &path)?.as_deref());
    Ok((path, state))
}
