use std::path::Path;
use std::time::Duration;

use gitio::{FolderMoveOutcome, Git, Oid};
use oplog::{apply_protected_with_step, new_op_id, unix_now, ApplyOutcome, Op, PidProbe};

use super::branch_move_for::branch_move_for;
use super::move_attempts::move_attempts;
use super::moved_or_refused::moved_or_refused;
use super::{move_op, BranchMove};
use crate::make::{folder_id, with_folder_lock, FolderError};
use crate::teardown::step_why;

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
            return Err(FolderError::NotAFolder {
                path: folder.to_path_buf(),
                reason: "its HEAD names no branch".to_string(),
            });
        };
        let step = branch_move_for(commit.as_ref(), old, new);
        if step == BranchMove::Elsewhere {
            return Err(FolderError::BranchElsewhere { branch, at: commit, old: old.clone(), new: new.clone() });
        }
        let files = || move_files(git, folder, old, new, index_tree, receipts);
        match step {
            BranchMove::Move => move_branch(git, &common, &branch, old, new, actor, files),
            BranchMove::AlreadyMoved | BranchMove::Elsewhere => files(),
        }
    })
}

fn move_files(
    git: &Git,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    index_tree: Option<&Oid>,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<(), FolderError> {
    let mut outcome = FolderMoveOutcome::Moved;
    for attempt in move_attempts(old, index_tree) {
        if let Some(tree) = attempt.set_index {
            git.set_index(folder, tree).map_err(FolderError::Git)?;
        }
        outcome = git.folder_move_with_receipts(folder, attempt.from, new, receipts).map_err(FolderError::Git)?;
        if outcome == FolderMoveOutcome::Moved {
            break;
        }
    }
    moved_or_refused(folder, outcome)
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
    match apply_with_files(git, common, &op, &files)? {
        ApplyOutcome::Done(_) => return Ok(()),
        ApplyOutcome::Repeated(_) => {
            let mut again = move_op(new_op_id(), actor.to_string(), unix_now(), branch, old, new);
            again.key = format!("{}:{}", again.key, again.op_id);
            if let ApplyOutcome::Done(_) = apply_with_files(git, common, &again, &files)? {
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

fn apply_with_files(
    git: &Git,
    common: &Path,
    op: &Op,
    files: &impl Fn() -> Result<(), FolderError>,
) -> Result<ApplyOutcome, FolderError> {
    let mut refused: Option<FolderError> = None;
    match apply_protected_with_step(git, common, op, &[], &[], || {
        files().map_err(|e| {
            let why = step_why(&e);
            refused = Some(e);
            why
        })
    }) {
        Ok(valued) => Ok(valued.outcome),
        Err(e) => Err(refused.take().unwrap_or(FolderError::Oplog(e))),
    }
}
