use std::path::{Path, PathBuf};

use wuji_api::FileSystem;
use wuji_types::GuardError;

use super::guard_hook_names::GUARD_HOOK_NAMES;
use super::guard_hook_script::guard_hook_script;
use super::old_guard_hook_script::old_guard_hook_script;
use super::read_optional::read_optional;

pub(crate) fn rewrite_old_hooks_in(fs: &dyn FileSystem, hooks_dir: &Path) -> Result<Vec<PathBuf>, GuardError> {
    let mut rewritten = Vec::new();
    for name in GUARD_HOOK_NAMES {
        let path = hooks_dir.join(name);
        if read_optional(fs, &path)?.is_some_and(|bytes| bytes == old_guard_hook_script(name).as_bytes()) {
            fs.write_whole_executable(&path, guard_hook_script(name).as_bytes())
                .map_err(|error| GuardError::Io { path: path.clone(), error })?;
            rewritten.push(path);
        }
    }
    Ok(rewritten)
}
