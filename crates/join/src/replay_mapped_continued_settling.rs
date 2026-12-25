use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory};
use crate::replay_mapped_continued_in::replay_mapped_continued_in;
use wuji_types::{JoinError, MappedReplay, Oid, Receipts, Settled};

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
