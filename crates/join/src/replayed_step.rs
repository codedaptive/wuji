use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory};
use crate::after_replay::after_replay;
use crate::after_replay_step::AfterReplayStep;
use crate::receipts::Receipts;
use crate::replay_settling::replay_settling;
use crate::settled::Settled;
use crate::{JoinRunError, RequestBase};
use wuji_types::Oid;

#[allow(clippy::too_many_arguments)]
pub(crate) fn replayed_step<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    fs: &dyn FileSystem,
    from_base: &Oid,
    request_ref: &str,
    request_tip: &Oid,
    onto: &Oid,
    keep: &RequestBase,
    before: &RequestBase,
    receipts: &Receipts,
) -> Result<Settled<AfterReplayStep>, JoinRunError> {
    let replayed = replay_settling(git, fs, from_base, request_ref, onto, receipts).map_err(JoinRunError::Replay)?;
    let step = after_replay(request_ref, request_tip, onto, &[], Some(keep), Some(before), replayed.answer);
    Ok(Settled { answer: step, settled: replayed.settled })
}
