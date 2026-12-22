use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::drop_with::drop_with;
use crate::make::FolderError;
use crate::teardown::SetAside;

pub fn drop_attempts_set_aside(
    git: &Git,
    zone: &str,
    request: &str,
    saved: &[(u32, bool)],
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<(Vec<u32>, Vec<SetAside>), FolderError> {
    drop_with(git, zone, request, saved, actor, pids, folders_wait)
}
