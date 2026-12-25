use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{FolderError, ProtectedRef, SweptRefs};

pub(crate) fn sweep_refs(
    memory: &FoldersMemory, actor: &str, zones: &[String], extra_refs: &[String], protected: &[ProtectedRef],
) -> Result<SweptRefs, FolderError> {
    memory.lock().calls.push(Call::SweepRefs {
        actor: actor.into(), zones: zones.to_vec(), extra_refs: extra_refs.to_vec(), protected: protected.to_vec(),
    });
    memory.take("sweep_refs", |answer| match answer {
        Answer::SweepRefs(result) => Ok(result),
        other => Err(other),
    })
}
