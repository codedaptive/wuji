use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory, LogOps};
use crate::accumulate_paths::accumulate_paths;
use crate::after_replay_step::AfterReplayStep;
use crate::base_join_read::BaseJoinRead;
use crate::make_partner_merge_settling::make_partner_merge_settling;
use crate::pause::pause;
use crate::rebased::rebased;
use crate::record_first_partners::record_first_partners;
use crate::replayed_step::replayed_step;
use crate::{BaseJoinAnswer, PartnerMerge, RequestBase};
use wuji_types::{JoinRunError, Oid, Receipts, Settled};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn remerged<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    request_ref: &str,
    request_tip: &Oid,
    base: &RequestBase,
    read: &BaseJoinRead,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<BaseJoinAnswer>, JoinRunError> {
    let partners = record_first_partners(&read.recorded, &read.current);
    let merged = make_partner_merge_settling(git, &read.zone_tip, &partners, receipts).map_err(JoinRunError::Replay)?;
    let new = match merged.answer {
        PartnerMerge::Conflicted { zone, files } => {
            return Ok(Settled { answer: BaseJoinAnswer::PartnersConflicted { zone, files }, settled: merged.settled })
        }
        PartnerMerge::Merged(new) => new,
    };
    let replayed = replayed_step(git, fs, &base.base, request_ref, request_tip, &new.base, &new, base, receipts)?;
    let settled = accumulate_paths(&merged.settled, &replayed.settled);
    let answer = match replayed.answer {
        AfterReplayStep::Rebase { from, to } => rebased(log, request_ref, from, to, base, new, actor)?,
        AfterReplayStep::Pause(state) => BaseJoinAnswer::Plain(pause(git, fs, folder, state)?),
    };
    Ok(Settled { answer, settled })
}
