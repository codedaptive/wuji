use crate::squash::{record_squash, squash_base, squash_commit, SquashAnswer, SquashStep};
use crate::squash_part::SquashPartError;
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, JoinOps, LogOps};
use wuji_types::{Oid, Receipts, Settled};

#[allow(clippy::too_many_arguments)]
pub(crate) fn squash_in_place<
    G: ?Sized + GitRefs + GitObjects + GitHistory + GitFolder,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
>(
    git: &G,
    log: &L,
    join: &J,
    zone: &str,
    origin: &Oid,
    source: Oid,
    actor: &str,
    message: Option<&str>,
    receipts: &Receipts,
) -> Result<Settled<SquashAnswer>, SquashPartError> {
    let base = squash_base(git, origin, &source)?;
    let Settled { answer, settled } = squash_commit(git, log, join, zone, origin, source, &base, message, receipts)?;
    let answer = match answer {
        SquashStep::Answered(answer) => answer,
        SquashStep::New(new) => record_squash(log, "land-squash", new, actor)?,
    };
    Ok(Settled { answer, settled })
}
