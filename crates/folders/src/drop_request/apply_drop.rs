//! apply_drop: applies one folder-drop op, its step tearing the folder down in the teardown's order.
//! No unit test: it appends to the op log and runs git; drop_op_tests covers the op as data and
//! failed_op_refusal_tests the failed record. tests/folders/drop.rs covers it through drop_request_set_aside: every
//! case that drops deletes the branch and snapshot ref and tears the folder down, and creates the kept refs it has.

use std::path::Path;

use gitio::{Git, Oid};
use oplog::{unix_now, ApplyOutcome};

use super::{drop_op, tear_down_dropped};
use crate::make::FolderError;
use crate::remove::{branch_moved, refs_left};
use crate::teardown::{apply_teardown_with, SetAside, Teardown};

/// Applies drop_op(`op_id`, `actor`, now, `branch`, `tip`, `snap`, `kept`) with apply_teardown_with and
/// tear_down_dropped as its step, in the teardown's order (SPEC-folders WO-folders-8): the intent is logged, the step
/// tears down `folders` (a named, present folder set aside and its entry removed; any other removed in place), then
/// the kept refs are created and the branch and snapshot ref deleted in one transaction. Answers the folders set aside,
/// for the caller's finish_set_aside. The step's error comes back as it is, with no ref moved. A Failed op is
/// refs_left's refusal for `folder`: StepRefused when its step refused, else RemovedRefsLeft. Repeated (not expected:
/// the key holds `op_id`) is RefMoved naming `branch` and where it is now.
#[allow(clippy::too_many_arguments)] // drop_op's inputs plus the folder named in refusals and the teardown
pub(crate) fn apply_drop(
    git: &Git,
    folder: &Path,
    op_id: String,
    branch: &str,
    tip: &Oid,
    snap: Option<(&str, &Oid)>,
    kept: &[(String, Oid)],
    actor: &str,
    folders: &[Teardown],
) -> Result<Vec<SetAside>, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = drop_op(op_id, actor.to_string(), unix_now(), branch, tip, snap, kept).map_err(FolderError::Git)?;
    match apply_teardown_with(git, &common, &op, &[], folders, &tear_down_dropped)? {
        (ApplyOutcome::Done(_), aside) => Ok(aside),
        (ApplyOutcome::Failed(record), _) => Err(refs_left(git, folder, branch, &record)?),
        (ApplyOutcome::Repeated(_), _) => Err(branch_moved(branch, git.read_ref(branch).map_err(FolderError::Git)?)),
    }
}
