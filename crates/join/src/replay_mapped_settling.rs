use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory};
use crate::replay_mapped_in::replay_mapped_in;
use wuji_types::{JoinError, MappedReplay, Oid, Receipts, Settled};

pub fn replay_mapped_settling<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    base: &Oid,
    tip: &str,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    replay_mapped_in(git, base, tip, onto, receipts)
}
