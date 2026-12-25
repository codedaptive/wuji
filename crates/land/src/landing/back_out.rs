use crate::landing::{back_out_batch, BackOutAnswer};
use wuji_api::{FileSystem, GitHistory, GitRefs, GitRepo, LogOps};
use wuji_types::{BatchBackOutAnswer, LandError, LandRefs};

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
