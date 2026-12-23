//! FolderLeft: a folder uninit_folder_checks finds may hold work that uninit cannot tell from files.
//! A bare type; tests/folders/uninit_checks.rs covers each finding.

use std::path::PathBuf;

use wuji_types::Oid;

/// One finding of uninit_folder_checks (SPEC-folders WO-folders-5 "uninit_folder_checks").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderLeft {
    /// A gone request or attempt folder whose snapshot ref `snapshot_ref` holds `snapshot`, a commit whose tree its
    /// branch tip lacks (or which no branch tip is left to compare with): its last snapshot may hold work no branch
    /// keeps.
    GoneSnapshot { path: PathBuf, snapshot_ref: String, snapshot: Oid },
    /// A folder whose presence is Unreachable, with why: its files cannot be read, so whether it holds work cannot be
    /// told.
    Unreachable { path: PathBuf, why: String },
}
