//! replay_settling: replay a request's commits onto a new base, settling the conflicted receipt paths, moving no ref.
//! No unit test: it only joins replay_in to gitio::Git; replay_in_tests cover the decisions. Integration
//! tests are to cover it: a clean replay giving the new tip with no ref moved; a conflict naming the commit, tree
//! and files; a `merge=union` file merging clean through `--attr-source` on both paths; a missing onto refused.
//! tests/receipts covers the settling through join_settling.

use crate::receipts::Receipts;
use crate::replay_in::replay_in;
use crate::settled::Settled;
use crate::{JoinError, ReplayResult};
use gitio::{Git, Oid};

/// Replays the commits of `base..tip` onto `onto`. `tip` is a full ref name (such as `refs/heads/topic`), read by
/// full name only. Uses git's replay when this git has a usable one; otherwise, to name a conflict, when git's
/// replay prints no update for the tip, or when it kept a commit the replay made empty (some gits' replay, such as
/// 2.46.0, do), replays commit by commit: merge-tree with `--merge-base=<parent>` and `--attr-source=<onto>`, then
/// commit-tree keeping the message, its trailers and the author. In that replay each merge's conflicted paths
/// `receipts` matches first take the running tip's entry (or none where it has none), then a conflicted path whose
/// key is remembered is filled; a commit whose conflicts all settle or fill replays clean. The answer treats empty
/// commits one way: a commit that becomes empty on the tip replayed so far is dropped, and a commit already empty at
/// its source (no change from its parent) is kept. Both paths read merge attributes from `onto`, and from
/// info/attributes whatever `onto` is, so it checks first that `onto` exists, before either. The answer lists the
/// paths settled, each once, in the order first settled: none when git's replay is the answer. Writes objects;
/// moves no ref.
pub fn replay_settling(
    git: &Git,
    base: &Oid,
    tip: &str,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<ReplayResult>, JoinError> {
    replay_in(git, base, tip, onto, receipts)
}
