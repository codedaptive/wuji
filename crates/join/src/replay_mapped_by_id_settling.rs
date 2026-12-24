use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory};
use crate::Receipts;
use crate::remembering::Remembering;
use crate::replay_fallback::replay_fallback;
use crate::Settled;
use crate::{JoinError, MappedReplay};
use wuji_types::{onto_found, tip_found, Oid};

pub fn replay_mapped_by_id_settling<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    base: &Oid,
    tip: &Oid,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    onto_found(git.rev_parse(onto.as_str())?, onto)?;
    tip_found(git.rev_parse(tip.as_str())?, tip.as_str())?;
    replay_fallback(git, base, tip, onto, Remembering::Off, receipts)
}
