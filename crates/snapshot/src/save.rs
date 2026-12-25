use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use crate::save_head::save_head;
use crate::save_message::save_message;
use crate::save_snapshot_onto::save_snapshot_onto;
use crate::snapshot_folder;
use wuji_types::{SaveError, SaveOutcome, SaveRule, SnapshotError, SnapshotTarget};

pub fn save<G, L>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    target: &SnapshotTarget,
    sentence: &str,
    extra_folders: &[String],
    size_cap: u64,
    rule: &SaveRule,
) -> Result<SaveOutcome, SaveError>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + GitRefs + ?Sized,
    L: LogOps + ?Sized,
{
    let subject = save_message(sentence)?;
    let (branch, head) = save_head(git.repo(), git.head(git.repo()).map_err(SnapshotError::Git)?)?;
    let snap = snapshot_folder(git, log, fs, target, extra_folders, size_cap)?;
    save_snapshot_onto(git, log, target, &subject, (branch, head.clone()), head, snap, rule)
        .map(|saved| saved.outcome)
}
