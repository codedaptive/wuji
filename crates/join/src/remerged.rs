//! remerged: join_on_base_with_settling's remerge, a new partner merge with the request's commits replayed onto it.
//! No unit test: it only composes make_partner_merge_settling, replayed_step, rebased and pause over gitio::Git.
//! tests/partner_base covers it in a throwaway repository, and tests/receipts/partners.rs
//! (join_on_base_with_settling_remerges_moved_partner) covers its settling.

use crate::accumulate_paths::accumulate_paths;
use crate::after_replay_step::AfterReplayStep;
use crate::base_join_read::BaseJoinRead;
use crate::make_partner_merge_settling::make_partner_merge_settling;
use crate::pause::pause;
use crate::rebased::rebased;
use crate::receipts::Receipts;
use crate::replayed_step::replayed_step;
use crate::settled::Settled;
use crate::{BaseJoinAnswer, JoinRunError, PartnerMerge, RequestBase};
use gitio::{Git, Oid};
use std::path::Path;

/// Makes the partner merge from `read`'s zone tip and current sides (make_partner_merge_settling); a conflict left
/// after settling is PartnersConflicted, nothing moved. Merged: the request's commits after `base` (from
/// `request_tip`) are replayed onto the new merge (replayed_step); clean, one op moves `request_ref` to the replayed
/// tip and answers Rebased with the new merge and its kept partners as the base (rebased, the op naming `actor`);
/// conflicted paths left pause as join does (pause, in `folder`). Every merge settles the conflicted paths
/// `receipts` matches to the side it merges onto. The answer lists the paths settled by the partner merge then the
/// replay, each once, in the order first settled.
#[allow(clippy::too_many_arguments)] // eight inputs, each a distinct fact of the join the caller asks for
pub(crate) fn remerged(
    git: &Git,
    folder: &Path,
    request_ref: &str,
    request_tip: &Oid,
    base: &RequestBase,
    read: &BaseJoinRead,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<BaseJoinAnswer>, JoinRunError> {
    let merged =
        make_partner_merge_settling(git, &read.zone_tip, &read.current, receipts).map_err(JoinRunError::Replay)?;
    let new = match merged.answer {
        PartnerMerge::Conflicted { zone, files } => {
            return Ok(Settled { answer: BaseJoinAnswer::PartnersConflicted { zone, files }, settled: merged.settled })
        }
        PartnerMerge::Merged(new) => new,
    };
    let replayed = replayed_step(git, &base.base, request_ref, request_tip, &new.base, &new, base, receipts)?;
    let settled = accumulate_paths(&merged.settled, &replayed.settled);
    let answer = match replayed.answer {
        AfterReplayStep::Rebase { from, to } => rebased(git, request_ref, from, to, base, new, actor)?,
        AfterReplayStep::Pause(state) => BaseJoinAnswer::Plain(pause(git, folder, state)?),
    };
    Ok(Settled { answer, settled })
}
