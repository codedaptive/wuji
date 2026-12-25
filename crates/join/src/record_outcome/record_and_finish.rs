use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory, LogOps};
use crate::finish_resolve::finish_resolve;
use crate::join_state::JoinState;
use crate::record_resolutions::record_resolutions;
use crate::resolve_partner_merge::resolve_partner_merge;
use crate::resolved_folder_tree::resolved_folder_tree;
use crate::save_join_state::save_join_state;
use wuji_types::{JoinAnswer, ResolvedBase, JoinRunError, Oid, Receipts, Settled};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn record_and_finish<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory,
    L: ?Sized + LogOps,
>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    git_dir: &Path,
    path: &Path,
    mut state: JoinState,
    tree: &Oid,
    resolved_tree: &Oid,
    from: Oid,
    to: Oid,
    not_replayed: Vec<Oid>,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<(JoinAnswer, Option<ResolvedBase>)>, JoinRunError> {
    let folder_tree = resolved_folder_tree(git, &state, tree)?;
    record_resolutions(git, fs, git_dir, &mut state, resolved_tree)?;
    let kept = resolve_partner_merge(git, fs, &state, &to, receipts)?;
    let (final_to, resolved) = kept.answer;
    state.rebased_to = Some(final_to.clone());
    state.folder_tree = Some(folder_tree.clone());
    save_join_state(fs, git_dir, &state)?;
    let answer =
        finish_resolve(log, fs, path, &state, from, final_to, Some(folder_tree), not_replayed, &resolved.base, actor)?;
    Ok(Settled { answer: (answer, Some(resolved)), settled: kept.settled })
}
