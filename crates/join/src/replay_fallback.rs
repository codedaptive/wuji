use wuji_api::{GitRepo, GitObjects, GitHistory};
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_commits::replay_commits;
use crate::settled::Settled;
use crate::{JoinError, MappedReplay};
use wuji_types::Oid;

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
