//! Tears a folder down and deletes its branch and snapshot ref by one journalled folder-remove op, and answers a
//! repeat of it. No unit test: it appends to the op log and runs git; remove_op_tests covers the op as data,
//! repeat_step_for_tests the repeat decision and failed_op_refusal_tests the failed record. tests/folders/removal.rs
//! covers it through remove's cases, and tests/folders/set_aside.rs through remove_set_aside's.

use std::path::Path;

use gitio::{Git, Oid};
use oplog::{new_op_id, unix_now, ApplyOutcome, OpRecord};

use super::repeat_step_for::repeat_step_for;
use super::{remove_op, RepeatStep};
use crate::make::{failed_op_refusal, FolderError};
use crate::teardown::{apply_teardown_set_aside, SetAside, Teardown};

/// Applies the folder-remove op for `branch` at `tip` and `snap` with apply_teardown_set_aside, in the teardown's
/// order (SPEC-folders WO-folders-8 "The teardown's order"): the intent is logged, the step tears down `folders` (a
/// named, present folder set aside and its entry removed; any other removed in place: its lock file off, git's
/// worktree remove without force, the lock file back on git's refusal), then the refs move. Answers the folders set
/// aside, for the caller's finish_set_aside; a repeat that runs no step answers none, and a refusal leaves any folder
/// its step set aside, with its record file, to sweep_set_aside.
/// The step's error comes back as it is (Git with git's refusal; Io naming the lock file when its write-back fails),
/// with nothing removed and no ref moved. A Failed op whose record is Stale ran its step, so `folder`'s worktree is
/// removed: it is RemovedRefsLeft naming the ref not where it was read and where it is now (a Failed record with
/// neither result names the branch). A StepRefused record means the step refused and the worktree stays: it passes
/// through as StepRefused. Repeated means that exact remove was logged before and the step did not run;
/// repeat_step_for decides from where the branch is now: Removed is done; Again applies the op again with a key
/// ending in its own op id, as make_branch does, answered as above; Moved, or a second Repeated, is RefMoved naming
/// the branch.
pub(crate) fn delete_folder_refs(
    git: &Git,
    folder: &Path,
    branch: &str,
    tip: &Oid,
    snap: Option<(&str, &Oid)>,
    actor: &str,
    folders: &[Teardown],
) -> Result<Vec<SetAside>, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = remove_op(new_op_id(), actor.to_string(), unix_now(), branch, tip, snap).map_err(FolderError::Git)?;
    let record = match apply_teardown_set_aside(git, &common, &op, &[], folders)? {
        (ApplyOutcome::Done(_), aside) => return Ok(aside),
        (ApplyOutcome::Failed(record), _) => record,
        (ApplyOutcome::Repeated(_), _) => {
            let now = git.read_ref(branch).map_err(FolderError::Git)?;
            match repeat_step_for(now.as_ref(), tip) {
                RepeatStep::Removed => return Ok(Vec::new()),
                RepeatStep::Moved => return Err(branch_moved(branch, now)),
                RepeatStep::Again => {
                    let mut again = remove_op(new_op_id(), actor.to_string(), unix_now(), branch, tip, snap)
                        .map_err(FolderError::Git)?;
                    again.key = format!("{}:{}", again.key, again.op_id);
                    match apply_teardown_set_aside(git, &common, &again, &[], folders)? {
                        (ApplyOutcome::Done(_), aside) => return Ok(aside),
                        (ApplyOutcome::Failed(record), _) => record,
                        (ApplyOutcome::Repeated(_), _) => {
                            return Err(branch_moved(branch, git.read_ref(branch).map_err(FolderError::Git)?))
                        }
                    }
                }
            }
        }
    };
    Err(refs_left(git, folder, branch, &record)?)
}

/// RefMoved naming `branch` and where it is now: nothing was torn down.
fn branch_moved(branch: &str, at: Option<Oid>) -> FolderError {
    FolderError::RefMoved {
        refname: branch.to_string(),
        at,
    }
}

/// The refusal for a Failed `record`: StepRefused as failed_op_refusal gives it, the step having refused; otherwise
/// the step ran, so RemovedRefsLeft for `folder`, naming the stale ref, or `branch` and where it is now when the
/// record names none.
fn refs_left(git: &Git, folder: &Path, branch: &str, record: &OpRecord) -> Result<FolderError, FolderError> {
    let (moved, at) = match failed_op_refusal(record) {
        Some(FolderError::RefMoved { refname, at }) => (refname, at),
        Some(other) => return Ok(other),
        None => (branch.to_string(), git.read_ref(branch).map_err(FolderError::Git)?),
    };
    Ok(FolderError::RemovedRefsLeft {
        path: folder.to_path_buf(),
        branch: branch.to_string(),
        moved,
        at,
    })
}
