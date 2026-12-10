//! replayed_step: join_on_base_with_settling's replay of a request onto its new base and the step after it.
//! No unit test: it only joins replay_settling to after_replay, whose after_replay_tests cover the step;
//! tests/partner_base covers it through join_on_base_with_settling.

use crate::after_replay::after_replay;
use crate::after_replay_step::AfterReplayStep;
use crate::receipts::Receipts;
use crate::replay_settling::replay_settling;
use crate::settled::Settled;
use crate::{JoinRunError, RequestBase};
use gitio::{Git, Oid};

/// Replays the request's commits after `from_base` onto `onto`, settling the conflicted paths `receipts` matches to
/// the running tip's side (replay_settling), and takes the step after it, a pause keeping `keep` as its base and
/// `before` as its base before. The answer lists the paths settled.
#[allow(clippy::too_many_arguments)] // eight inputs, each a distinct fact of the replay and the pause it may keep
pub(crate) fn replayed_step(
    git: &Git,
    from_base: &Oid,
    request_ref: &str,
    request_tip: &Oid,
    onto: &Oid,
    keep: &RequestBase,
    before: &RequestBase,
    receipts: &Receipts,
) -> Result<Settled<AfterReplayStep>, JoinRunError> {
    let replayed = replay_settling(git, from_base, request_ref, onto, receipts).map_err(JoinRunError::Replay)?;
    let step = after_replay(request_ref, request_tip, onto, &[], Some(keep), Some(before), replayed.answer);
    Ok(Settled { answer: step, settled: replayed.settled })
}
