//! UnreachableFolder: a folder a ref sweep names and leaves alone because it cannot be reached now.
//! A bare type; tests/folders/sweeps.rs covers it through sweep_refs_named.

use std::path::PathBuf;

/// A worktree git lists whose root cannot be reached now: `path` as git listed it, and `why` it cannot be reached.
/// Nothing of it is touched by the sweep that names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreachableFolder {
    pub path: PathBuf,
    pub why: String,
}
