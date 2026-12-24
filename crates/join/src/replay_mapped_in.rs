use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory};
use crate::Receipts;
use crate::remembering::Remembering;
use crate::replay_fallback::replay_fallback;
use crate::Settled;
use crate::{JoinError, MappedReplay};
use wuji_types::{onto_found, tip_found, Oid};

pub(crate) fn replay_mapped_in<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    base: &Oid,
    tip: &str,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    onto_found(git.rev_parse(onto.as_str())?, onto)?;
    let tip_oid = tip_found(git.read_ref(tip)?, tip)?;
    replay_fallback(git, base, &tip_oid, onto, Remembering::Off, receipts)
}
