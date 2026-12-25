use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory};
use crate::join_state::JoinState;
use crate::remove_join_state::remove_join_state;
use crate::resolve_partner_merge::resolve_partner_merge;
use crate::state_base_after::state_base_after;
use wuji_types::{JoinAnswer, ResolvedBase, JoinRunError, Oid, Receipts, Settled};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn resume_finish<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    fs: &dyn FileSystem,
    path: &Path,
    state: JoinState,
    from: Oid,
    to: Oid,
    folder_tree: Option<Oid>,
    receipts: &Receipts,
) -> Result<Settled<(JoinAnswer, Option<ResolvedBase>)>, JoinRunError> {
    let kept = resolve_partner_merge(git, fs, &state, &to, receipts)?;
    let resolved = match kept.answer {
        (tip, resolved) if tip == to => resolved,
        _ => ResolvedBase { base: state_base_after(&state), left_partners: Vec::new() },
    };
    remove_join_state(fs, path)?;
    let answer = JoinAnswer::Rebased { request_ref: state.request_ref, from, to, folder_tree, not_replayed: vec![] };
    Ok(Settled { answer: (answer, Some(resolved)), settled: kept.settled })
}
