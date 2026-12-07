//! RootAnswer: what lstat of a folder's root said, with the walk up when it was not found.
//! Covered by presence_decision_tests (as input) and the ZITs in tests/folders/presence.rs.

use super::WalkAnswer;

/// A folder; something that is not a folder (a symlink among them); not found, with the walk up from it; or
/// another lstat error, holding the error's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RootAnswer {
    Folder,
    NotFolder,
    NotFound(WalkAnswer),
    Failed(String),
}
