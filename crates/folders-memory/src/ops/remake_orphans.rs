use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::PathBuf;
use wuji_types::RemakeStopped;

pub(crate) fn remake_orphans(
    memory: &FoldersMemory, zone: &str, request: &str, actor: &str,
) -> Result<Vec<PathBuf>, RemakeStopped> {
    memory.lock().calls.push(Call::RemakeOrphans {
        zone: zone.into(), request: request.into(), actor: actor.into(),
    });
    memory.take("remake_orphans", |answer| match answer {
        Answer::RemakeOrphans(result) => Ok(result),
        other => Err(other),
    })
}
