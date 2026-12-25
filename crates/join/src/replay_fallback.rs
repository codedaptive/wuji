use wuji_api::{GitRepo, GitObjects, GitHistory};
use crate::range_has_merge::range_has_merge;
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
    let commits = if range_has_merge(git, base, tip)? {
        git.first_parent_list(base, tip)?
    } else {
        git.rev_list(base, tip)?
    };
    replay_commits(git, onto, onto, &commits, remembering, receipts)
}
