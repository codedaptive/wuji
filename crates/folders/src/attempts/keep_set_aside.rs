use std::time::Duration;

use gitio::{Git, Oid};
use oplog::PidProbe;

use super::keep_with::keep_with;
use crate::make::FolderError;
use crate::teardown::{FolderLocks, SetAside};

#[allow(clippy::too_many_arguments)]
pub fn keep_set_aside(
    git: &Git,
    zone: &str,
    request: &str,
    k: u32,
    saved: &[(u32, bool)],
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<(Oid, Oid, Vec<SetAside>), FolderError> {
    keep_with(git, zone, request, k, saved, actor, FolderLocks { pids, folders_wait })
}
