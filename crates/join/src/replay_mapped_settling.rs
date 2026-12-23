use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory};
use crate::receipts::Receipts;
use crate::replay_mapped_in::replay_mapped_in;
use crate::settled::Settled;
use crate::{JoinError, MappedReplay};
use wuji_types::Oid;

pub fn replay_mapped_settling<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    base: &Oid,
    tip: &str,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    replay_mapped_in(git, base, tip, onto, receipts)
}
