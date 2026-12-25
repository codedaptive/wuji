use wuji_api::{GitFolder, GitHistory, GitObjects, GitRepo, LogOps};
use crate::save_head::save_head;
use crate::save_message::save_message;
use crate::save_snapshot_onto::save_snapshot_onto;
use wuji_types::{SaveError, SaveRule, SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget};
use wuji_types::{Oid};

pub fn save_from_snapshot<G, L>(
    git: &G,
    log: &L,
    target: &SnapshotTarget,
    sentence: &str,
    built_on: &Oid,
    snap: SnapshotOutcome,
    rule: &SaveRule,
) -> Result<SavedWithSnapshot, SaveError>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + ?Sized,
    L: LogOps + ?Sized,
{
    let subject = save_message(sentence)?;
    let head = save_head(git.repo(), git.head(git.repo()).map_err(SnapshotError::Git)?)?;
    save_snapshot_onto(git, log, target, &subject, head, built_on.clone(), snap, rule)
}
