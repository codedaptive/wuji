//! apply_teardown: one op that tears folders down and moves its refs, in the teardown's fixed, journalled order.
//! No unit test: it runs git and appends to the op log. Covered by the removal, sweep and attempts ZITs in
//! tests/folders/.

use std::path::Path;

use gitio::Git;
use oplog::{apply_protected_with_step, ApplyOutcome, Op, OplogError, ProtectedRef};

use super::{tear_down_folders, teardown_values, Teardown};
use crate::make::FolderError;

/// Runs `op` through oplog::apply_protected_with_step on `common` with `protected`, in the teardown's order
/// (SPEC-folders WO-folders-8 "The teardown's order"): the op's intent is written with teardown_values(`folders`)
/// (each folder present or gone, and a gone one's evidence), which its closing record carries too; its step tears
/// down `folders` (tear_down_folders: each folder's lock file off, then git's worktree remove without force, the lock file back
/// on git's refusal); the refs move in the op's transaction; the op closes. The outcome comes back as oplog gives
/// it. An op whose key is already Done answers Repeated and runs no step. A failing step closes the intent as
/// refused by its step, moves no ref, and returns the step's own error (Git, Io, or whatever it refused with); any
/// other op log refusal is Oplog.
pub(crate) fn apply_teardown(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
) -> Result<ApplyOutcome, FolderError> {
    // apply_protected_with_step returns the step's error and its own through one Err, so the step keeps its
    // FolderError here and gives the op log an OplogError for the record's why.
    let mut refused: Option<FolderError> = None;
    match apply_protected_with_step(git, common, op, protected, &teardown_values(folders), || {
        tear_down_folders(git, folders).map_err(|e| {
            let why = step_why(&e);
            refused = Some(e);
            why
        })
    }) {
        Ok(valued) => Ok(valued.outcome),
        Err(e) => Err(refused.take().unwrap_or(FolderError::Oplog(e))),
    }
}

/// The OplogError a refused step gives the op log, whose text is the record's why: git's error and a file error as
/// they are, anything else as its text.
fn step_why(e: &FolderError) -> OplogError {
    match e {
        FolderError::Git(e) => OplogError::Git(e.clone()),
        FolderError::Io { path, source } => OplogError::Io {
            path: path.clone(),
            source: std::io::Error::new(source.kind(), source.to_string()),
        },
        other => OplogError::Malformed {
            line: None,
            reason: other.to_string(),
        },
    }
}
