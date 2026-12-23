use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory};
use crate::receipts::Receipts;
use crate::replay_mapped_continued_in::replay_mapped_continued_in;
use crate::settled::Settled;
use crate::{JoinError, MappedReplay};
use wuji_types::Oid;

pub fn replay_mapped_continued_settling<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    onto: &Oid,
    commit: &Oid,
    resolved: &Oid,
    replayed_tip: &Oid,
    remaining: &[Oid],
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    replay_mapped_continued_in(git, onto, commit, resolved, replayed_tip, remaining, receipts)
}
