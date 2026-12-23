use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory};
use crate::check_onto::check_onto;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_fallback::replay_fallback;
use crate::settled::Settled;
use crate::{JoinError, MappedReplay};
use wuji_types::Oid;

pub(crate) fn replay_mapped_in<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    base: &Oid,
    tip: &str,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    check_onto(git, onto)?;
    let tip_oid = git.read_ref(tip)?.ok_or_else(|| JoinError::TipMissing(tip.to_string()))?;
    replay_fallback(git, base, &tip_oid, onto, Remembering::Off, receipts)
}
