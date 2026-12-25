use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{DiskReport, FolderError, ProtectedRef};

pub(crate) fn disk(
    memory: &FoldersMemory, now: u64, idle_days: u64, zones: &[String], extra_refs: &[String],
    protected: &[ProtectedRef],
) -> Result<DiskReport, FolderError> {
    memory.lock().calls.push(Call::Disk {
        now, idle_days, zones: zones.to_vec(), extra_refs: extra_refs.to_vec(), protected: protected.to_vec(),
    });
    memory.take("disk", |answer| match answer {
        Answer::Disk(result) => Ok(result),
        other => Err(other),
    })
}
