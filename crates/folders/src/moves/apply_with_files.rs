//! Run a folder step inside a single logged ref operation.

use std::path::Path;

use gitio::Git;
use oplog::{apply_protected_with_step, ApplyOutcome, Op, ProtectedRef};

use crate::make::FolderError;
use crate::teardown::step_why;

/// Runs `op` through oplog's step form with the caller's protected refs and no values, `files` its step. The step keeps its
/// FolderError and gives the op log step_why's OplogError for the record's why, since apply_protected_with_step
/// returns the step's error and its own through one Err; any other op log refusal is Oplog.
pub(super) fn apply_with_files(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    files: &impl Fn() -> Result<(), FolderError>,
) -> Result<ApplyOutcome, FolderError> {
    let mut refused: Option<FolderError> = None;
    match apply_protected_with_step(git, common, op, protected, &[], || {
        files().map_err(|e| {
            let why = step_why(&e);
            refused = Some(e);
            why
        })
    }) {
        Ok(valued) => Ok(valued.outcome),
        Err(e) => Err(refused.take().unwrap_or(FolderError::Oplog(e))),
    }
}
