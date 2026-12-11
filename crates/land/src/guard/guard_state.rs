//! GuardState: what guard_status found. A bare type. tests/land_rit/guard_installation.rs compares whole values
//! of it from guard_status (installed, untouched and with a foreign pre-push); tests/guard_zit/shared_hooks.rs checks
//! `shared` and `relative`.

use std::path::PathBuf;

use super::{HookState, SharedHooksPath};
use crate::LandRefs;

/// The branches guard.json names (None without one), the hooks folder git runs, each hook's state there, and
/// whether check_hooks_path would refuse core.hooksPath.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardState {
    pub refs: Option<LandRefs>,
    pub hooks_dir: PathBuf,
    pub reference_transaction: HookState,
    pub pre_push: HookState,
    /// Some when check_hooks_path would refuse core.hooksPath as Shared; the hooks above are still reported.
    pub shared: Option<SharedHooksPath>,
    /// Some(the value as written) when check_hooks_path would refuse it as Relative; the hooks are still reported.
    pub relative: Option<PathBuf>,
}
