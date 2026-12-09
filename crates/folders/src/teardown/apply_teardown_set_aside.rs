//! apply_teardown_set_aside: one op that tears folders down, setting present ones aside, and moves its refs, in the
//! teardown's fixed, journalled order.
//! No unit test: it runs git and appends to the op log. Covered by the removal, sweep, attempts and set-aside ZITs in
//! tests/folders/.

use std::path::Path;

use gitio::Git;
use oplog::{apply_protected_with_step, ApplyOutcome, Op, ProtectedRef};

use super::{step_why, tear_down_folders, teardown_values, SetAside, Teardown};
use crate::make::FolderError;

/// Runs `op` through oplog::apply_protected_with_step on `common` with `protected`, in the teardown's order
/// (SPEC-folders WO-folders-8 "The teardown's order"): the op's intent is written with teardown_values(`folders`)
/// (each folder present or gone, a gone one's evidence, and a present one's set-aside path), which its closing record
/// carries too; its step is tear_down_folders with the op's id and key (a named, present folder set aside and its
/// entry removed; any other removed in place, its lock file off first and back on git's refusal); the refs move in
/// the op's transaction; the op closes. Answers the outcome as oplog gives it, with the folders set aside, whose files
/// the caller deletes with finish_set_aside once it holds no lock. An op whose key is already Done answers Repeated,
/// runs no step and sets nothing aside. A failing step closes the intent as refused by its step, moves no ref, and
/// returns the step's own error (Git, Io, or whatever it refused with); any other op log refusal is Oplog.
pub(crate) fn apply_teardown_set_aside(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
) -> Result<(ApplyOutcome, Vec<SetAside>), FolderError> {
    // apply_protected_with_step returns the step's error and its own through one Err, so the step keeps its
    // FolderError here and gives the op log step_why's OplogError for the record's why.
    let mut refused: Option<FolderError> = None;
    let mut set_aside = Vec::new();
    match apply_protected_with_step(git, common, op, protected, &teardown_values(folders), || {
        match tear_down_folders(git, common, &op.op_id, &op.key, folders) {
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
