use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{ApplyOutcome, ProtectedRef};

use super::{hold_differing, joined_leftovers, leftover_branches, sweep_folders, sweep_pick, sweep_refs_op, SweptRefs};
use crate::make::{failed_op_refusal, FolderError, LockWait};
use crate::teardown::apply_teardown;

#[allow(clippy::too_many_arguments)]
pub fn sweep_refs<G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    actor: &str,
    zones: &[String],
    extra_refs: &[String],
    protected: &[ProtectedRef],
    wait: LockWait<'_>,
) -> Result<SweptRefs, FolderError> {
    let refs = git.list_refs("refs/").map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let (checked_out, gone, unreachable) = sweep_folders(git, fs, worktrees)?;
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
        let op = sweep_refs_op(log.new_op_id(), actor.to_string(), log.unix_now(), &picked).map_err(FolderError::Git)?;
        if let ApplyOutcome::Failed(record) =
            apply_teardown(git, log, fs, &common, &op, protected, &teardowns, wait)?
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
