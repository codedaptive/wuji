use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitHistory, GitRefs, GitRepo, LogOps};
use wuji_types::ApplyOutcome;

use super::kept_on_values::kept_on_values;
use super::repeat_step_for::repeat_step_for;
use super::{branch_moved, recorded_kept, refs_left, remove_op, FolderRefs, Kept, RepeatStep};
use crate::make::{FolderError, LockWait};
use crate::plan::dropped_ref;
use crate::teardown::{apply_teardown_set_aside, SetAside, Teardown};

#[allow(clippy::too_many_arguments)]
pub(crate) fn delete_folder_refs<G: GitRepo + GitRefs + GitHistory + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    refs: FolderRefs<'_>,
    actor: &str,
    folders: &[Teardown],
    wait: LockWait<'_>,
) -> Result<(Vec<SetAside>, Option<Kept>), FolderError> {
    let FolderRefs { branch, tip, snap, keep } = refs;
    let common = git.common_dir().map_err(FolderError::Git)?;
    let build_op = || {
        let id = log.new_op_id();
        let kept = keep
            .map(|(zone, request, _)| dropped_ref(zone, request, &id, "branch"))
            .transpose()
            .map_err(FolderError::Plan)?
            .map(|name| (name, tip.clone()));
        remove_op(id, actor.to_string(), log.unix_now(), branch, tip, snap, kept.as_slice())
            .map(|op| (op, kept.map(|(name, _)| name)))
            .map_err(FolderError::Git)
    };
    let on = keep.map(|(_, _, on)| on);
    let extra = kept_on_values(on);
    let answer = |aside, name: Option<String>| {
        Ok((aside, name.zip(on).map(|(ref_name, on)| Kept { ref_name, on })))
    };
    let (op, name) = build_op()?;
    let (valued, aside) = apply_teardown_set_aside(git, log, fs, &common, &op, &[], folders, &extra, wait)?;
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
                    let (valued, aside) = apply_teardown_set_aside(git, log, fs, &common, &again, &[], folders, &extra, wait)?;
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
