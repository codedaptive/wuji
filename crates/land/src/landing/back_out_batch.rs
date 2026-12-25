use crate::landing::back_out_onto;
use wuji_api::{FileSystem, GitHistory, GitRefs, GitRepo, LogOps};
use wuji_types::{BatchBackOutAnswer, LandError, LandRefs};

pub fn back_out_batch<G: ?Sized + GitRepo + GitRefs + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    actor: &str,
) -> Result<BatchBackOutAnswer, LandError> {
    back_out_onto(git, log, fs, refs, actor, None)
}
