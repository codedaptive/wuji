use std::path::Path;
use std::time::Duration;

use gitio::{Git, Oid};
use oplog::{new_op_id, unix_now, ApplyOutcome, PidProbe};

use super::apply_with_files::apply_with_files;
use super::branch_move_for::branch_move_for;
use super::move_files::move_files;
use super::{move_op, BranchMove};
use crate::make::{folder_id, not_a_folder, with_folder_lock, FolderError};

#[allow(clippy::too_many_arguments)]
pub fn move_folder_with_receipts(
    git: &Git,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    saved: bool,
    actor: &str,
    index_tree: Option<&Oid>,
    receipts: &dyn Fn(&Path) -> bool,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<(), FolderError> {
    if !saved {
        return Err(FolderError::NotSaved { path: folder.to_path_buf() });
    }
    let common = git.common_dir().map_err(FolderError::Git)?;
    let id = folder_id(&git.git_dir(folder).map_err(FolderError::Git)?)?;
    with_folder_lock(git, &common, &id, &format!("folder:move:{id}"), folders_wait, pids, || {
        let (branch, commit) = git.head(folder).map_err(FolderError::Git)?;
        let Some(branch) = branch else {
            return Err(not_a_folder(folder, "its HEAD names no branch"));
        };
        let files = || move_files(git, folder, old, new, index_tree, receipts);
        match branch_move_for(commit.as_ref(), old, new) {
            BranchMove::Move => move_branch(git, &common, &branch, old, new, actor, files),
            BranchMove::AlreadyMoved => files(),
            BranchMove::Elsewhere => Err(FolderError::BranchElsewhere {
                branch, at: commit, old: old.clone(), new: new.clone(),
            }),
        }
    })
}

fn move_branch(
    git: &Git,
    common: &Path,
    branch: &str,
    old: &Oid,
    new: &Oid,
    actor: &str,
    files: impl Fn() -> Result<(), FolderError>,
) -> Result<(), FolderError> {
    let op = move_op(new_op_id(), actor.to_string(), unix_now(), branch, old, new);
    match apply_with_files(git, common, &op, &[], &files)? {
        ApplyOutcome::Done(_) => return Ok(()),
        ApplyOutcome::Repeated(_) => {
            let mut again = move_op(new_op_id(), actor.to_string(), unix_now(), branch, old, new);
            again.key = format!("{}:{}", again.key, again.op_id);
            if let ApplyOutcome::Done(_) = apply_with_files(git, common, &again, &[], &files)? {
                return Ok(());
            }
        }
        ApplyOutcome::Failed(_) => {}
    }
    Err(FolderError::BranchElsewhere {
        branch: branch.to_string(),
        at: git.read_ref(branch).map_err(FolderError::Git)?,
        old: old.clone(),
        new: new.clone(),
    })
}
