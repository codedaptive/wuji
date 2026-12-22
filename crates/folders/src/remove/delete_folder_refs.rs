use std::path::Path;

use gitio::{Git, Oid};
use oplog::{new_op_id, unix_now, ApplyOutcome};

use super::repeat_step_for::repeat_step_for;
use super::{branch_moved, refs_left, remove_op, RepeatStep};
use crate::make::FolderError;
use crate::plan::dropped_ref;
use crate::teardown::{apply_teardown_set_aside, SetAside, Teardown};

pub(crate) fn delete_folder_refs(
    git: &Git,
    folder: &Path,
    branch: &str,
    tip: &Oid,
    snap: Option<(&str, &Oid)>,
    keep: Option<(&str, &str)>,
    actor: &str,
    folders: &[Teardown],
) -> Result<Vec<SetAside>, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let build_op = || {
        let id = new_op_id();
        let mut kept = Vec::new();
        if let Some((zone, request)) = keep {
            kept.push((dropped_ref(zone, request, &id, "branch").map_err(FolderError::Plan)?, tip.clone()));
        }
        remove_op(id, actor.to_string(), unix_now(), branch, tip, snap, &kept).map_err(FolderError::Git)
    };
    let op = build_op()?;
    let record = match apply_teardown_set_aside(git, &common, &op, &[], folders)? {
        (ApplyOutcome::Done(_), aside) => return Ok(aside),
        (ApplyOutcome::Failed(record), _) => record,
        (ApplyOutcome::Repeated(_), _) => {
            let now = git.read_ref(branch).map_err(FolderError::Git)?;
            match repeat_step_for(now.as_ref(), tip) {
                RepeatStep::Removed => return Ok(Vec::new()),
                RepeatStep::Moved => return Err(branch_moved(branch, now)),
                RepeatStep::Again => {
                    let mut again = build_op()?;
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
