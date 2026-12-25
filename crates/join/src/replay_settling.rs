use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory};
use crate::replay_in::replay_in;
use wuji_types::{JoinError, Oid, Receipts, ReplayResult, Settled};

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
