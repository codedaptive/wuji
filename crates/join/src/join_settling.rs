use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory, LogOps};
use crate::join_recording::join_recording;
use wuji_types::{JoinAnswer, JoinRunError, Receipts, Settled};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub fn join_settling<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    zone: &str,
    request_ref: &str,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<JoinAnswer>, JoinRunError> {
    let zone_ref = format!("refs/heads/zone/{zone}");
    join_recording(git, log, fs, folder, &zone_ref, request_ref, actor, None, None, None, receipts)
}
