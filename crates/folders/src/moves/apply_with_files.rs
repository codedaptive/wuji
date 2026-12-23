use wuji_api::LogOps;

use wuji_types::{ApplyOutcome, Op, ProtectedRef};

use crate::make::FolderError;
use crate::teardown::step_why;

pub(super) fn apply_with_files<L: LogOps>(
    log: &L,
    op: &Op,
    protected: &[ProtectedRef],
    files: &impl Fn() -> Result<(), FolderError>,
) -> Result<ApplyOutcome, FolderError> {
    let mut refused: Option<FolderError> = None;
    match log.apply_protected_with_step(op, protected, &[], || {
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
