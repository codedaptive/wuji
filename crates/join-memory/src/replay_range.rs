use crate::{JoinMemory, JoinMemoryAnswer as Answer};
use wuji_api::GitRefs;
use wuji_types::{JoinError, MappedReplay, Oid, ReplayResult, Settled};

pub(crate) type Replay = Result<Settled<MappedReplay>, JoinError>;

pub(crate) fn range<G: ?Sized + GitRefs>(
    join: &JoinMemory<'_, G>, base: &Oid, tip: &Oid, onto: &Oid, method: &str,
    pick: impl FnMut(Answer) -> Result<Replay, Answer>,
) -> Replay {
    if tip != base {
        return join.take(method, pick);
    }
    let answer = MappedReplay { result: ReplayResult::Clean(onto.clone()), mapped: Vec::new() };
    Ok(Settled { answer, settled: Vec::new() })
}
