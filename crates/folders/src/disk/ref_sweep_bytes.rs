use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects};
use wuji_types::{FolderError, Oid, ProtectedRef};

use crate::sweep::{hold_differing, joined_leftovers, leftover_branches, sweep_folders, sweep_pick};

pub(crate) fn ref_sweep_bytes<G: ?Sized + GitFolder + GitHistory + GitObjects>(
    git: &G,
    fs: &dyn FileSystem,
    refs: &[(Oid, String)],
    zones: &[String],
    extra_refs: &[String],
    protected: &[ProtectedRef],
) -> Result<(usize, u64), FolderError> {
    let (checked_out, gone, _) = sweep_folders(fs, git.worktree_list().map_err(FolderError::Git)?)?;
    let candidates = leftover_branches(refs, &checked_out)
        .into_iter()
        .map(|leftover| {
            let base = git.merge_base(&leftover.tip, &leftover.zone_tip).map_err(FolderError::Git)?;
            Ok((leftover, base))
        })
        .collect::<Result<Vec<_>, FolderError>>()?;
    let mut joined = joined_leftovers(candidates);
    hold_differing(git, refs, gone, &mut joined)?;
    let refnames: Vec<String> = sweep_pick(refs, zones, &joined, extra_refs, protected)?
        .into_iter()
        .map(|(refname, _)| refname)
        .collect();
    Ok((refnames.len(), git.disk_usage_only(&refnames).map_err(FolderError::Git)?))
}
