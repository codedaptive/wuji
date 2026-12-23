use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory};
use crate::receipts::Receipts;
use crate::replay_in::replay_in;
use crate::settled::Settled;
use crate::{JoinError, ReplayResult};
use wuji_types::Oid;

pub fn replay_settling<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    fs: &dyn FileSystem,
    base: &Oid,
    tip: &str,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<ReplayResult>, JoinError> {
    replay_in(git, fs, base, tip, onto, receipts)
}
