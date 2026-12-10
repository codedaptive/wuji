//! apply_teardown_with: one op that tears folders down with a given step and moves its refs, in the teardown's
//! fixed, journalled order.
//! No unit test: it runs git and appends to the op log. Covered by the removal, sweep, attempts and set-aside ZITs in
//! tests/folders/ through apply_teardown_set_aside, and by the drop ZITs through apply_drop.

use std::path::Path;

use gitio::Git;
use oplog::{apply_protected_with_step, ApplyOutcome, Op, ProtectedRef};

use super::{step_why, teardown_values, SetAside, Teardown};
use crate::make::FolderError;

/// A teardown's step: given git, the common dir, the op's id and key and the folders, it tears them down and answers
/// the folders it set aside.
type TearStep<'a> = &'a dyn Fn(&Git, &Path, &str, &str, &[Teardown]) -> Result<Vec<SetAside>, FolderError>;

/// Runs `op` through oplog::apply_protected_with_step on `common` with `protected`, in the teardown's order
/// (SPEC-folders WO-folders-8 "The teardown's order"): the op's intent is written with teardown_values(`folders`),
/// which its closing record carries too; its step is `tear`, called with `git`, `common`, the op's id and key and
/// `folders`; the refs move in the op's transaction; the op closes. Answers the outcome as oplog gives it, with the
/// folders `tear` set aside. An op whose key is already Done answers Repeated, runs no step and sets nothing aside. A
/// failing step closes the intent as refused by its step, moves no ref, and returns the step's own error; any other
/// op log refusal is Oplog.
pub(crate) fn apply_teardown_with(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
    tear: TearStep<'_>,
) -> Result<(ApplyOutcome, Vec<SetAside>), FolderError> {
    // apply_protected_with_step returns the step's error and its own through one Err, so the step keeps its
    // FolderError here and gives the op log step_why's OplogError for the record's why.
    let mut refused: Option<FolderError> = None;
    let mut set_aside = Vec::new();
    match apply_protected_with_step(git, common, op, protected, &teardown_values(folders), || {
        match tear(git, common, &op.op_id, &op.key, folders) {
            Ok(done) => {
                set_aside = done;
                Ok(())
            }
            Err(e) => {
                let why = step_why(&e);
                refused = Some(e);
                Err(why)
            }
        }
    }) {
        Ok(valued) => Ok((valued.outcome, set_aside)),
        Err(e) => Err(refused.take().unwrap_or(FolderError::Oplog(e))),
    }
}
