//! SetAsideLeft: a set-aside folder or file that could not be deleted (SPEC-folders WO-folders-8 "Set aside").
//! A bare type; the set-aside ZITs in tests/folders/ exercise it.

use std::path::PathBuf;

/// `path` (a set-aside folder, a set-aside file, or the folder of those files) was left, and `why`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAsideLeft {
    pub path: PathBuf,
    pub why: String,
}
