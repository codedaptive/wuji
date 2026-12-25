use gitio::Git;
use snapshot::{save_from_snapshot, snapshot_folder_formatted};
use wuji_api::{GitFolder, GitRepo, LogOps};
use wuji_system::System;
use wuji_types::{FormatterRun, SaveError, SaveRule, SavedWithSnapshot, SnapshotError, SnapshotTarget};

use verbs::config::SnapshotSettings;

pub(crate) fn save_from_formatted<L: LogOps>(
    git: &Git,
    log: &L,
    target: &SnapshotTarget,
    sentence: &str,
    settings: &SnapshotSettings,
    rule: &SaveRule,
) -> Result<(SavedWithSnapshot, Option<FormatterRun>, bool), (SaveError, bool)> {
    let (excludes, cap, formatter) = (&settings.excludes, settings.cap_bytes, settings.formatter.as_ref());
    let mut taken = snapshot_folder_formatted(git, log, &System, &System, target, excludes, cap, formatter)
        .map_err(|error| (SaveError::Snapshot(error), false))?;
    let written = taken.written;
    let formatted = taken.formatted.take();
    let folder = git.repo();
    let (_, head) = git.head(folder).map_err(|error| (SaveError::Snapshot(SnapshotError::Git(error)), written))?;
    let Some(built_on) = head else {
        let unborn = SnapshotError::UnbornHead { folder: folder.to_path_buf() };
        return Err((SaveError::Snapshot(unborn), written));
    };
    let saved = save_from_snapshot(git, log, target, sentence, &built_on, taken, rule)
        .map_err(|error| (error, written))?;
    Ok((saved, formatted, written))
}
