//! SetAside: one folder a teardown set aside, whose files are still to be deleted (SPEC-folders WO-folders-8 "Set
//! aside").
//! A bare type; the set-aside ZITs in tests/folders/ exercise it.

use std::path::PathBuf;

/// A folder renamed to `path` by a teardown, its entry removed, and `file`, the record that lets sweep_set_aside
/// delete it when finish_set_aside does not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetAside {
    /// The set-aside folder.
    pub path: PathBuf,
    /// Its record file, `<common>/wuji/set-aside/<name>`.
    pub file: PathBuf,
}
