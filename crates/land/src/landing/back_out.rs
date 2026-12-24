use crate::landing::{back_out_batch, BackOutAnswer, BatchBackOutAnswer, LandError};
use crate::squash::LandRefs;
use wuji_api::{FileSystem, GitHistory, GitRefs, GitRepo, LogOps};

pub fn back_out<G: ?Sized + GitRepo + GitRefs + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    actor: &str,
) -> Result<BackOutAnswer, LandError> {
    Ok(match back_out_batch(git, log, fs, refs, actor)? {
        BatchBackOutAnswer::BackedOut { change_id, .. } => BackOutAnswer::BackedOut { change_id },
        BatchBackOutAnswer::NothingToBackOut => BackOutAnswer::NothingToBackOut,
    })
}
