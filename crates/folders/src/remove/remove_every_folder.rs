use std::path::PathBuf;
use std::time::Duration;

use gitio::Git;
use oplog::{new_op_id, unix_now, ApplyOutcome, PidProbe};

use super::listed_wuji_folders::listed_wuji_folders;
use super::order_every_folder::order_every_folder;
use super::remove_every_op::remove_every_op;
use super::Removed;
use crate::make::{failed_op_refusal, FolderError};
use crate::teardown::{apply_teardown_set_aside, name_set_aside, teardown_for, SetAside, Teardown};

type EveryRemoved = (Vec<(PathBuf, Removed)>, Vec<SetAside>);

pub fn remove_every_folder(
    git: &Git,
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<EveryRemoved, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let teardowns = order_every_folder(listed_wuji_folders(git)?)
        .iter()
        .map(|(worktree, _)| teardown_for(git, worktree))
        .collect::<Result<Vec<Teardown>, FolderError>>()?;
    let mut removed = Vec::new();
    let mut aside = Vec::new();
    for teardown in teardowns {
        let path = teardown.path.clone();
        let found = match teardown.gone.clone() {
            Some(evidence) => Removed::Gone { evidence, kept: None },
            None => Removed::Present { kept: None },
        };
        let named = name_set_aside(vec![teardown]);
        let op = remove_every_op(new_op_id(), actor.to_string(), unix_now(), &path);
        let (valued, set) = apply_teardown_set_aside(git, &common, &op, &[], &named, &[], pids, folders_wait)?;
        match valued.outcome {
            ApplyOutcome::Done(_) => aside.extend(set),
            ApplyOutcome::Failed(record) => {
                return Err(failed_op_refusal(&record).unwrap_or_else(|| FolderError::StepRefused {
                    why: format!("the folder-remove op for {} closed failed", path.display()),
                }))
            }
            ApplyOutcome::Repeated(_) => {
                return Err(FolderError::StepRefused {
                    why: format!(
                        "{}: its folder-remove op {} was logged as done before, so its step did not run",
                        path.display(),
                        op.key
                    ),
                })
            }
        }
        removed.push((path, found));
    }
    Ok((removed, aside))
}
