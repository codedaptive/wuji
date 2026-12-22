use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{new_op_id, unix_now, ApplyOutcome, PidProbe};

use super::kept_on_values::kept_on_values;
use super::repeat_step_for::repeat_step_for;
use super::{branch_moved, recorded_kept, refs_left, remove_op, FolderRefs, Kept, RepeatStep};
use crate::make::FolderError;
use crate::plan::dropped_ref;
use crate::teardown::{apply_teardown_set_aside, SetAside, Teardown};

pub(crate) fn delete_folder_refs(
    git: &Git,
    folder: &Path,
    refs: FolderRefs<'_>,
    actor: &str,
    folders: &[Teardown],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<(Vec<SetAside>, Option<Kept>), FolderError> {
    let FolderRefs { branch, tip, snap, keep } = refs;
    let common = git.common_dir().map_err(FolderError::Git)?;
    let build_op = || {
        let id = new_op_id();
        let kept = keep
            .map(|(zone, request, _)| dropped_ref(zone, request, &id, "branch"))
            .transpose()
            .map_err(FolderError::Plan)?
            .map(|name| (name, tip.clone()));
        remove_op(id, actor.to_string(), unix_now(), branch, tip, snap, kept.as_slice())
            .map(|op| (op, kept.map(|(name, _)| name)))
            .map_err(FolderError::Git)
    };
    let on = keep.map(|(_, _, on)| on);
    let extra = kept_on_values(on);
    let answer = |aside, name: Option<String>| {
        Ok((aside, name.zip(on).map(|(ref_name, on)| Kept { ref_name, on })))
    };
    let (op, name) = build_op()?;
    let (valued, aside) = apply_teardown_set_aside(git, &common, &op, &[], folders, &extra, pids, folders_wait)?;
    let record = match valued.outcome {
        ApplyOutcome::Done(_) => return answer(aside, name),
        ApplyOutcome::Failed(record) => record,
        ApplyOutcome::Repeated(record) => {
            let now = git.read_ref(branch).map_err(FolderError::Git)?;
            match repeat_step_for(now.as_ref(), tip) {
                RepeatStep::Removed => {
                    return Ok((aside, recorded_kept(&record.op_id, &record.moves, &valued.values)?))
                }
                RepeatStep::Moved => return Err(branch_moved(branch, now)),
                RepeatStep::Again => {
                    let (mut again, again_name) = build_op()?;
                    again.key = format!("{}:{}", again.key, again.op_id);
                    let (valued, aside) = apply_teardown_set_aside(git, &common, &again, &[], folders, &extra, pids, folders_wait)?;
                    match valued.outcome {
                        ApplyOutcome::Done(_) => return answer(aside, again_name),
                        ApplyOutcome::Failed(record) => record,
                        ApplyOutcome::Repeated(_) => {
                            return Err(branch_moved(branch, git.read_ref(branch).map_err(FolderError::Git)?))
                        }
                    }
                }
            }
        }
    };
    Err(refs_left(git, folder, branch, &record)?)
}
