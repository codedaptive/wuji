use std::path::Path;

use wuji_api::{GitFolder, GitRefs, GitRepo, LogOps};
use wuji_types::{ApplyOutcome, Oid};

use super::apply_with_files::apply_with_files;
use super::branch_move_for::branch_move_for;
use super::move_files::move_files;
use super::{move_op, BranchMove};
use crate::make::{folder_id, not_a_folder, with_folder_lock, FolderError, LockWait};

#[allow(clippy::too_many_arguments)]
pub fn move_folder_with_receipts<G: GitRepo + GitRefs + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    saved: bool,
    actor: &str,
    index_tree: Option<&Oid>,
    receipts: &dyn Fn(&Path) -> bool,
    wait: LockWait<'_>,
) -> Result<(), FolderError> {
    if !saved {
        return Err(FolderError::NotSaved { path: folder.to_path_buf() });
    }
    let id = folder_id(&git.git_dir(folder).map_err(FolderError::Git)?)?;
    with_folder_lock(log, &id, &format!("folder:move:{id}"), wait, || {
        let (branch, commit) = git.head(folder).map_err(FolderError::Git)?;
        let Some(branch) = branch else {
            return Err(not_a_folder(folder, "its HEAD names no branch"));
        };
        let files = || move_files(git, folder, old, new, index_tree, receipts);
        match branch_move_for(commit.as_ref(), old, new) {
            BranchMove::Move => move_branch(git, log, &branch, old, new, actor, files),
            BranchMove::AlreadyMoved => files(),
            BranchMove::Elsewhere => Err(FolderError::BranchElsewhere {
                branch, at: commit, old: old.clone(), new: new.clone(),
            }),
        }
    })
}

fn move_branch<G: GitRefs + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    branch: &str,
    old: &Oid,
    new: &Oid,
    actor: &str,
    files: impl Fn() -> Result<(), FolderError>,
) -> Result<(), FolderError> {
    let op = move_op(log.new_op_id(), actor.to_string(), log.unix_now(), branch, old, new);
    match apply_with_files(log, &op, &[], &files)? {
        ApplyOutcome::Done(_) => return Ok(()),
        ApplyOutcome::Repeated(_) => {
            let mut again = move_op(log.new_op_id(), actor.to_string(), log.unix_now(), branch, old, new);
            again.key = format!("{}:{}", again.key, again.op_id);
            if let ApplyOutcome::Done(_) = apply_with_files(log, &again, &[], &files)? {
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
