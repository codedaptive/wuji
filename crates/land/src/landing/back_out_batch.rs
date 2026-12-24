use crate::landing::{back_out_onto, BatchBackOutAnswer, LandError};
use crate::squash::LandRefs;
use wuji_api::{FileSystem, GitHistory, GitRefs, GitRepo, LogOps};

pub fn back_out_batch<G: ?Sized + GitRepo + GitRefs + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    actor: &str,
) -> Result<BatchBackOutAnswer, LandError> {
    back_out_onto(git, log, fs, refs, actor, None)
}
