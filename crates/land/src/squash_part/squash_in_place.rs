use crate::squash::{record_squash, squash_base, squash_commit, SquashAnswer, SquashStep};
use crate::squash_part::SquashPartError;
use gitio::{Git, Oid};
use join::{Receipts, Settled};

/// The squash from `source` with base squash_base(origin, source), each conflicted path `receipts` matches settled
/// to origin's side, recorded by its own `land-squash` op when new, as squash_with_commit_hooks_settling does from the
/// zone tip. The answer comes with the paths settled.
pub(crate) fn squash_in_place(
    git: &Git,
    zone: &str,
    origin: &Oid,
    source: Oid,
    actor: &str,
    message: Option<&str>,
    receipts: &Receipts,
) -> Result<Settled<SquashAnswer>, SquashPartError> {
    let base = squash_base(git, origin, &source)?;
    let Settled { answer, settled } = squash_commit(git, zone, origin, source, &base, message, receipts)?;
    let answer = match answer {
        SquashStep::Answered(answer) => answer,
        SquashStep::New(new) => record_squash(git, "land-squash", new, actor)?,
    };
    Ok(Settled { answer, settled })
}
