//! read_hook: one hook's path and state in a hooks folder. It reads a file, so it has no unit test.
//! tests/land_rit/guard_installation.rs reaches it for Wuji's two hooks through guard_status and guard_install_chained;
//! tests/guard_zit/chain.rs for chain hooks through guard_install_chained and guard_chain_status.

use std::path::{Path, PathBuf};

use super::classify_hook::classify_hook;
use super::read_optional::read_optional;
use super::{GuardError, HookState};

/// `hooks_dir/<name>` and what is there: Missing, Wuji (the guard's script for `name`) or Foreign.
pub(crate) fn read_hook(hooks_dir: &Path, name: &str) -> Result<(PathBuf, HookState), GuardError> {
    let path = hooks_dir.join(name);
    let state = classify_hook(name, read_optional(&path)?.as_deref());
    Ok((path, state))
}
