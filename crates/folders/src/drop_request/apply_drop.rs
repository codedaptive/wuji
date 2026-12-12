use std::path::Path;
use std::time::Duration;

use gitio::{Git, Oid};
use oplog::{unix_now, ApplyOutcome, PidProbe};

use super::{drop_op, tear_down_dropped};
use crate::make::FolderError;
use crate::remove::{branch_moved, refs_left};
use crate::teardown::{apply_teardown_with, SetAside, Teardown};

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_drop(
    git: &Git,
    folder: &Path,
    op_id: String,
    branch: &str,
    tip: &Oid,
    snap: Option<(&str, &Oid)>,
    kept: &[(String, Oid)],
    actor: &str,
    folders: &[Teardown],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<Vec<SetAside>, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = drop_op(op_id, actor.to_string(), unix_now(), branch, tip, snap, kept).map_err(FolderError::Git)?;
    match apply_teardown_with(git, &common, &op, &[], folders, &tear_down_dropped, pids, folders_wait)? {
        (ApplyOutcome::Done(_), aside) => Ok(aside),
        (ApplyOutcome::Failed(record), _) => Err(refs_left(git, folder, branch, &record)?),
        (ApplyOutcome::Repeated(_), _) => Err(branch_moved(branch, git.read_ref(branch).map_err(FolderError::Git)?)),
    }
}
