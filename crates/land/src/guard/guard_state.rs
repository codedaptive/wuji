use std::path::PathBuf;

use super::{HookState, SharedHooksPath};
use crate::LandRefs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardState {
    pub refs: Option<LandRefs>,
    pub protected: Vec<String>,
    pub hooks_dir: PathBuf,
    pub reference_transaction: HookState,
    pub pre_push: HookState,
    pub shared: Option<SharedHooksPath>,
    pub relative: Option<PathBuf>,
}
