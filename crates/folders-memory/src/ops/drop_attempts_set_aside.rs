use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{request_branch, FolderError, SetAside};

pub(crate) fn drop_attempts_set_aside(
    memory: &FoldersMemory, zone: &str, request: &str, saved: &[(u32, bool)], actor: &str,
) -> Result<(Vec<u32>, Vec<SetAside>), FolderError> {
    memory.lock().calls.push(Call::DropAttemptsSetAside {
        zone: zone.into(), request: request.into(), saved: saved.to_vec(), actor: actor.into(),
    });
    request_branch(zone, request).map_err(FolderError::Plan)?;
    memory.take("drop_attempts_set_aside", |answer| match answer {
        Answer::DropAttemptsSetAside(result) => Ok(result),
        other => Err(other),
    })
}
