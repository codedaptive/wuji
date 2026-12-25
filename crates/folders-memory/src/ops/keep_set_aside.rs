use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{attempt_branch, FolderError, Oid, SetAside};

pub(crate) fn keep_set_aside(
    memory: &FoldersMemory, zone: &str, request: &str, k: u32, saved: &[(u32, bool)], actor: &str,
) -> Result<(Oid, Oid, Vec<SetAside>), FolderError> {
    memory.lock().calls.push(Call::KeepSetAside {
        zone: zone.into(), request: request.into(), k, saved: saved.to_vec(), actor: actor.into(),
    });
    attempt_branch(zone, request, k).map_err(FolderError::Plan)?;
    memory.take("keep_set_aside", |answer| match answer {
        Answer::KeepSetAside(result) => Ok(result),
        other => Err(other),
    })
}
