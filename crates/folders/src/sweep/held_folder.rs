//! HeldFolder: a gone, joined folder a ref sweep leaves alone because tearing it down would lose work.
//! A bare type; tests/folders/sweeps.rs covers it through sweep_refs.

use std::path::PathBuf;

/// A gone folder whose branch has joined, held by the sweep that names it: `path` as git listed it, and `why` it is
/// held. Nothing of it is touched: its worktree entry, branch, snapshot ref and record stay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldFolder {
    pub path: PathBuf,
    pub why: String,
}
