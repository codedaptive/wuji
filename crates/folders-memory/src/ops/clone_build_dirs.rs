use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::BuildDirClone;

pub(crate) fn clone_build_dirs(
    memory: &FoldersMemory, parent: &Path, folder: &Path, build_dirs: &[String],
) -> Vec<BuildDirClone> {
    memory.lock().calls.push(Call::CloneBuildDirs {
        parent: parent.into(), folder: folder.into(), build_dirs: build_dirs.to_vec(),
    });
    memory.take("clone_build_dirs", |answer| match answer {
        Answer::CloneBuildDirs(result) => Ok(result),
        other => Err(other),
    })
}
