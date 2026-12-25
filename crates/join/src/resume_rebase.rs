use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory, LogOps};
use crate::finish_resolve::finish_resolve;
use crate::join_state::JoinState;
use crate::resolve_partner_merge::resolve_partner_merge;
use crate::save_join_state::save_join_state;
use crate::{JoinAnswer, ResolvedBase};
use wuji_types::{JoinRunError, Oid, Receipts, Settled};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn resume_rebase<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory,
    L: ?Sized + LogOps,
>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    git_dir: &Path,
    path: &Path,
    mut state: JoinState,
    from: Oid,
    to: Oid,
    folder_tree: Option<Oid>,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<(JoinAnswer, Option<ResolvedBase>)>, JoinRunError> {
    let kept = resolve_partner_merge(git, fs, &state, &to, receipts)?;
    let (tip, resolved) = kept.answer;
    if tip != to {
        state.rebased_to = Some(tip.clone());
        save_join_state(fs, git_dir, &state)?;
    }
    let answer = finish_resolve(log, fs, path, &state, from, tip, folder_tree, &resolved.base, actor)?;
    Ok(Settled { answer: (answer, Some(resolved)), settled: kept.settled })
}
