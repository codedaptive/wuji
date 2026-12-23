use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory};
use crate::check_onto::check_onto;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_fallback::replay_fallback;
use crate::settled::Settled;
use crate::{JoinError, MappedReplay};
use wuji_types::Oid;

pub fn replay_mapped_by_id_settling<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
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
