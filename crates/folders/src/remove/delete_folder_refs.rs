use std::path::Path;
use std::time::Duration;

use gitio::{Git, Oid};
use oplog::{new_op_id, unix_now, ApplyOutcome, PidProbe};

use super::repeat_step_for::repeat_step_for;
use super::{branch_moved, refs_left, remove_op, RepeatStep};
use crate::make::FolderError;
use crate::teardown::{apply_teardown_set_aside, SetAside, Teardown};

#[allow(clippy::too_many_arguments)]
pub(crate) fn delete_folder_refs(
    git: &Git,
    folder: &Path,
    branch: &str,
    tip: &Oid,
    snap: Option<(&str, &Oid)>,
    actor: &str,
    folders: &[Teardown],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<Vec<SetAside>, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = remove_op(new_op_id(), actor.to_string(), unix_now(), branch, tip, snap).map_err(FolderError::Git)?;
    let record = match apply_teardown_set_aside(git, &common, &op, &[], folders, pids, folders_wait)? {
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
                    match apply_teardown_set_aside(git, &common, &again, &[], folders, pids, folders_wait)? {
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
