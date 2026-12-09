//! read_hooks: each of Wuji's two guard hooks' path and state in one hooks folder. It reads files, so it has no unit
//! test. tests/land_rit/guard_installation.rs asserts missing, Wuji's and foreign hooks through guard_status.

use std::path::{Path, PathBuf};

use super::guard_hook_names::GUARD_HOOK_NAMES;
use super::read_hook::read_hook;
use super::{GuardError, HookState};

/// For each name in GUARD_HOOK_NAMES, in that order: read_hook's path and state under `hooks_dir`.
pub(crate) fn read_hooks(hooks_dir: &Path) -> Result<[(PathBuf, HookState); 2], GuardError> {
    Ok([read_hook(hooks_dir, GUARD_HOOK_NAMES[0])?, read_hook(hooks_dir, GUARD_HOOK_NAMES[1])?])
}
