use crate::squash::{request_squash_ref, LandRefs};
use crate::withdraw::{withdraw_ref, WithdrawAnswer, WithdrawError};
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};

pub fn withdraw_request<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    zone: &str,
    request: &str,
    actor: &str,
) -> Result<WithdrawAnswer, WithdrawError> {
    withdraw_ref(git, log, fs, refs, zone, &request_squash_ref(zone, request), actor)
}
