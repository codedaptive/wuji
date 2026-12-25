use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{FolderError, RestartZone, Restarted};

pub(crate) fn restart_zone_waiting(
    memory: &FoldersMemory, request: &RestartZone<'_>,
) -> Result<Restarted, FolderError> {
    memory.lock().calls.push(Call::RestartZoneWaiting {
        zone: request.zone.into(), start: request.start.clone(), origin_branch: request.origin_branch.into(),
        paths: request.paths.to_vec(), actor: request.actor.into(), key: request.key.map(str::to_string),
        protected: request.protected.to_vec(),
    });
    memory.take("restart_zone_waiting", |answer| match answer {
        Answer::RestartZoneWaiting(result) => Ok(result),
        other => Err(other),
    })
}
