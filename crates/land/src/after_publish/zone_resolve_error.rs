//! ZoneResolveError: why resolve_zone_replay refused or stopped. A declaration only; zone_resolve_error_display_tests
//! exercises its texts, zone_resolve_error_source_tests its source.

use crate::guard::GuardError;
use gitio::{GitError, Oid, TreeWithPathsAnswerError};
use join::{JoinError, JoinRunError, MarkedFile};
use oplog::{OpRecord, OplogError};
use std::path::PathBuf;

/// A resolve_zone_replay refusal. Debug only: GuardError, OplogError and JoinRunError are neither Clone nor Eq.
#[derive(Debug)]
pub enum ZoneResolveError {
    /// A git run failed.
    Git(GitError),
    /// join's resolved_commit_of or replay_mapped_continued_settling refused.
    Join(JoinError),
    /// The op log's apply failed.
    Oplog(OplogError),
    /// apply answered Failed (a ref was not at its expected value) or Repeated with this record; nothing moved and
    /// the state was kept.
    Op(OpRecord),
    /// These conflicted files still hold conflict-marker lines; nothing moved.
    StillMarked { files: Vec<MarkedFile> },
    /// `refname` is at `actual`, not at `expected` where the paused replay left it (None: absent); the state at
    /// `state` was kept and nothing moved.
    StateStale { state: PathBuf, refname: String, expected: Option<Oid>, actual: Option<Oid> },
    /// There is no state file at `state`: no zone replay is paused in this folder.
    NothingToResolve { state: PathBuf },
    /// The state file at `path` cannot be read or is not in the layout land writes, for `reason`; it was kept.
    NotOurs { path: PathBuf, reason: String },
    /// Writing or removing the state file failed.
    Write(GuardError),
    /// join's read_marked_files or write_conflicted_files failed.
    Files(JoinRunError),
    /// Building the resolved tree or the folder tree failed.
    Tree(TreeWithPathsAnswerError),
    /// A path in the state to write is not UTF-8, so it cannot be written without loss; nothing was written.
    Unencodable { path: PathBuf },
}
