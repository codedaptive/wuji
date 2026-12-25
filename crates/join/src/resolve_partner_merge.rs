use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory};
use crate::accumulate_paths::accumulate_paths;
use crate::join_state::JoinState;
use crate::make_partner_merge_settling::make_partner_merge_settling;
use crate::remembering::Remembering;
use crate::replay_fallback::replay_fallback;
use crate::state_base_after::state_base_after;
use crate::{LeftPartner, PartnerMerge, ResolvedBase};
use wuji_types::{JoinRunError, Oid, Receipts, ReplayResult, Settled};

pub(crate) fn resolve_partner_merge<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    fs: &dyn FileSystem,
    state: &JoinState,
    to: &Oid,
    receipts: &Receipts,
) -> Result<Settled<(Oid, ResolvedBase)>, JoinRunError> {
    let on_onto = |left_partners| (to.clone(), ResolvedBase { base: state_base_after(state), left_partners });
    let before = match &state.base_before {
        Some(before) if !before.partners.is_empty() && state_base_after(state).partners.is_empty() => before,
        _ => return Ok(Settled { answer: on_onto(Vec::new()), settled: Vec::new() }),
    };
    let merged = make_partner_merge_settling(git, &state.onto, &before.partners, receipts)
        .map_err(JoinRunError::Replay)?;
    let merge = match merged.answer {
        PartnerMerge::Conflicted { zone, files } => {
            return Ok(Settled { answer: on_onto(vec![LeftPartner { zone, files }]), settled: merged.settled })
        }
        PartnerMerge::Merged(merge) => merge,
    };
    if merge.partners.is_empty() {
        return Ok(Settled { answer: on_onto(Vec::new()), settled: merged.settled });
    }
    if git.is_ancestor(&merge.base, to).map_err(JoinRunError::Git)? {
        let kept = ResolvedBase { base: merge, left_partners: Vec::new() };
        return Ok(Settled { answer: (to.clone(), kept), settled: merged.settled });
    }
    let replayed = replay_fallback(git, &state.onto, to, &merge.base, Remembering::On(fs), receipts)
        .map_err(JoinRunError::Replay)?;
    let settled = accumulate_paths(&merged.settled, &replayed.settled);
    let answer = match replayed.answer.result {
        ReplayResult::Clean(new) => (new, ResolvedBase { base: merge, left_partners: Vec::new() }),
        ReplayResult::Conflicted { files, .. } => on_onto(
            merge.partners.into_iter().map(|partner| LeftPartner { zone: partner.zone, files: files.clone() }).collect(),
        ),
    };
    Ok(Settled { answer, settled })
}
