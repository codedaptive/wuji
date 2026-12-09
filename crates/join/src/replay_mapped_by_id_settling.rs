//! replay_mapped_by_id_settling: replay_mapped_settling for a tip given by commit id, so a commit no ref names can
//! be replayed and mapped, moving no ref.
//! No unit test: it only joins check_onto, gitio's rev_parse and replay_fallback over gitio::Git; the ZITs (by_id_*)
//! in tests/replay_mapped/main.rs cover it. tests/receipts/mapped.rs covers its settling with a matcher:
//! replay_mapped_by_id_settling_conflict and replay_mapped_by_id_settling_deduplicates (a path settled by two commits
//! listed once).

use crate::check_onto::check_onto;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_fallback::replay_fallback;
use crate::settled::Settled;
use crate::{JoinError, MappedReplay};
use gitio::{Git, Oid};

/// replay_mapped_settling with the tip given by its commit id, for a commit no ref names: no ref is read or moved.
/// Checks first that `onto` exists; a `tip` that names no commit is TipMissing with that id. Otherwise the answer
/// is replay_mapped_settling's: the commits of `base..tip` replayed onto `onto` commit by commit, each merge's
/// conflicted paths `receipts` matches taking the running tip's entry first, each commit mapped, oldest first, to
/// the running tip after it, a commit dropped as empty mapped to the running tip before it (or to `onto`), and on a
/// conflict only the commits before the conflicted one mapped; no remembered resolution is read. The answer lists
/// the paths settled, each once, in the order first settled. Writes objects.
pub fn replay_mapped_by_id_settling(
    git: &Git,
    base: &Oid,
    tip: &Oid,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    check_onto(git, onto)?;
    if git.rev_parse(tip.as_str())?.is_none() {
        return Err(JoinError::TipMissing(tip.to_string()));
    }
    replay_fallback(git, base, tip, onto, Remembering::Off, receipts)
}
