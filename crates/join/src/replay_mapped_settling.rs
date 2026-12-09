//! replay_mapped_settling: replay a request's commits onto a new base and say which zone commit stands for each,
//! settling the conflicted receipt paths, moving no ref.
//! No unit test: it only joins replay_mapped_in to gitio::Git; replay_mapped_in_tests cover the decisions and the
//! ZITs in tests/replay_mapped/main.rs cover it. tests/receipts/mapped.rs covers its settling with a matcher:
//! replay_mapped_settling_conflict and replay_mapped_settling_deduplicates (a path settled by two commits listed once).

use crate::receipts::Receipts;
use crate::replay_mapped_in::replay_mapped_in;
use crate::settled::Settled;
use crate::{JoinError, MappedReplay};
use gitio::{Git, Oid};

/// Replays the commits of `base..tip` onto `onto` commit by commit, as replay's commit-by-commit path does, and
/// maps each commit, oldest first, to the running tip after it: a commit dropped as empty maps to the running tip
/// before it, or to `onto` when nothing before it was kept. `tip` is a full ref name (such as `refs/heads/topic`),
/// read by full name only. Each merge's conflicted paths `receipts` matches take the running tip's entry (or none
/// where it has none) first. Given the same `receipts` as replay_settling, the result has the same outcome as replay_settling's
/// for the range (same trees, messages, authors and chain; commit ids may differ), except that replay_settling fills
/// a conflicted path whose key is remembered and this reads no remembered resolution. Conflicted: only the commits
/// before the conflicted one are mapped; the conflicted commit and the remaining commits are not. The answer lists
/// the paths settled, each once, in the order first settled. Checks first that `onto` exists. Writes objects; moves
/// no ref.
pub fn replay_mapped_settling(
    git: &Git,
    base: &Oid,
    tip: &str,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    replay_mapped_in(git, base, tip, onto, receipts)
}
