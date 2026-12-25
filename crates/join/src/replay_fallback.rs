use wuji_api::{GitRepo, GitObjects, GitHistory};
use crate::remembering::Remembering;
use crate::replay_commits::replay_commits;
use wuji_types::{JoinError, MappedReplay, Oid, Receipts, Settled};

pub(crate) fn replay_fallback<G: ?Sized + GitRepo + GitObjects + GitHistory>(
    git: &G,
    base: &Oid,
    tip: &Oid,
    onto: &Oid,
    remembering: Remembering<'_>,
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    replay_commits(git, onto, onto, &git.rev_list(base, tip)?, remembering, receipts)
}
