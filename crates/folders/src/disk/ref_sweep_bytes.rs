use wuji_api::{GitFolder, GitHistory, GitObjects};
use wuji_types::{FolderError, Oid, ProtectedRef};

use crate::sweep::{joined_leftovers, leftover_branches, sweep_pick};

pub(crate) fn ref_sweep_bytes<G: ?Sized + GitFolder + GitHistory + GitObjects>(
    git: &G,
    refs: &[(Oid, String)],
    zones: &[String],
    extra_refs: &[String],
    protected: &[ProtectedRef],
) -> Result<(usize, u64), FolderError> {
    let checked_out: Vec<String> =
        git.worktree_list().map_err(FolderError::Git)?.into_iter().filter_map(|w| w.branch).collect();
    let candidates = leftover_branches(refs, &checked_out)
        .into_iter()
        .map(|leftover| {
            let base = git.merge_base(&leftover.tip, &leftover.zone_tip).map_err(FolderError::Git)?;
            Ok((leftover, base))
        })
        .collect::<Result<Vec<_>, FolderError>>()?;
    let refnames: Vec<String> = sweep_pick(refs, zones, &joined_leftovers(candidates), extra_refs, protected)?
        .into_iter()
        .map(|(refname, _)| refname)
        .collect();
    Ok((refnames.len(), git.disk_usage_only(&refnames).map_err(FolderError::Git)?))
}
