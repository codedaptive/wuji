use crate::squash::squash_ref;
use crate::withdraw::withdraw_ref;
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{LandRefs, WithdrawAnswer, WithdrawError};

pub fn withdraw<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    zone: &str,
    actor: &str,
) -> Result<WithdrawAnswer, WithdrawError> {
    withdraw_ref(git, log, fs, refs, zone, &squash_ref(zone), actor)
}
