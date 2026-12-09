//! replay_mapped_continued_settling: continue a replay_mapped_settling that stopped Conflicted, from the resolved
//! commit, mapping each commit and settling the conflicted receipt paths, moving no ref.
//! No unit test: it only joins replay_mapped_continued_in to gitio::Git; replay_mapped_continued_in_tests cover the
//! decisions and the ZITs in tests/replay_mapped/continued.rs cover it.

use crate::receipts::Receipts;
use crate::replay_mapped_continued_in::replay_mapped_continued_in;
use crate::settled::Settled;
use crate::{JoinError, MappedReplay};
use gitio::{Git, Oid};

/// Continues a replay_mapped_settling that stopped Conflicted at `commit`, after the caller has written `resolved`: a
/// commit of the resolved tree on `replayed_tip` with `commit`'s message and author, which resolved_commit_of makes.
/// Checks first that `onto` exists. The emptied-commit rule (dropped_as_emptied) is applied to `resolved` as to any
/// replayed commit: when it drops it, the replay goes on from `replayed_tip`. Then `remaining` is replayed onto that
/// tip commit by commit, as replay_mapped_settling does: the same emptied-commit rule, conflicted paths `receipts`
/// matches settled to the running tip's side, and the same Conflicted answer, with no remembered resolution read. The
/// mapping starts with `commit` mapped to `resolved` (to `replayed_tip` when dropped), then each of `remaining` mapped
/// as replay_mapped_settling maps them; on a new conflict only the commits before it. The answer lists the paths
/// settled, each once. Writes objects; moves no ref.
// Each argument is a plain field of the paused replay; a struct would be a new public type for one call.
#[allow(clippy::too_many_arguments)]
pub fn replay_mapped_continued_settling(
    git: &Git,
    onto: &Oid,
    commit: &Oid,
    resolved: &Oid,
    replayed_tip: &Oid,
    remaining: &[Oid],
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    replay_mapped_continued_in(git, onto, commit, resolved, replayed_tip, remaining, receipts)
}
