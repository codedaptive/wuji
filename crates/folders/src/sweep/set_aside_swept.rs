//! SetAsideSwept: what sweep_set_aside deleted and left (SPEC-folders WO-folders-8 "Set aside").
//! A bare type; the sweep_set_aside ZITs in tests/folders/ exercise it.

use std::path::PathBuf;

use crate::teardown::SetAsideLeft;

/// The set-aside folders sweep_set_aside deleted, and each path it left (a folder it could not delete, a file it
/// could not read, or the folder of those files) with why.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetAsideSwept {
    pub deleted: Vec<PathBuf>,
    pub left: Vec<SetAsideLeft>,
}
