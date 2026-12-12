use std::time::Duration;

use gitio::Git;
use oplog::{new_op_id, unix_now, ApplyOutcome, PidProbe, ProtectedRef};

use super::{hold_differing, joined_leftovers, leftover_branches, sweep_folders, sweep_pick, sweep_refs_op, SweptRefs};
use crate::make::{failed_op_refusal, FolderError};
use crate::teardown::apply_teardown;

pub fn sweep_refs(
    git: &Git,
    actor: &str,
    zones: &[String],
    extra_refs: &[String],
    protected: &[ProtectedRef],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<SweptRefs, FolderError> {
    let refs = git.list_refs("refs/").map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let (checked_out, gone, unreachable) = sweep_folders(git, worktrees)?;
    let candidates = leftover_branches(&refs, &checked_out)
        .into_iter()
        .map(|leftover| {
            let base = git.merge_base(&leftover.tip, &leftover.zone_tip).map_err(FolderError::Git)?;
            Ok((leftover, base))
        })
        .collect::<Result<Vec<_>, FolderError>>()?;
    let mut joined = joined_leftovers(candidates);
    let (teardowns, held) = hold_differing(git, &refs, gone, &mut joined)?;
    let picked = sweep_pick(&refs, zones, &joined, extra_refs, protected)?;
    if let Some((first, _)) = picked.first() {
        let common = git.common_dir().map_err(FolderError::Git)?;
        let op = sweep_refs_op(new_op_id(), actor.to_string(), unix_now(), &picked).map_err(FolderError::Git)?;
        if let ApplyOutcome::Failed(record) =
            apply_teardown(git, &common, &op, protected, &teardowns, pids, folders_wait)?
        {
            return Err(match failed_op_refusal(&record) {
                Some(err) => err,
                None => FolderError::RefMoved {
                    refname: first.clone(),
                    at: git.read_ref(first).map_err(FolderError::Git)?,
                },
            });
        }
    }
    git.maintenance().map_err(FolderError::Git)?;

    let gone = if picked.is_empty() { Vec::new() } else { teardowns.into_iter().map(|t| t.path).collect() };
    Ok(SweptRefs {
        deleted: picked.into_iter().map(|(refname, _)| refname).collect(),
        gone,
        unreachable,
        held,
    })
}
