use crate::io_refusal::io_refusal;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{GitError, TreeEntryKind};

pub(crate) fn write_file(
    files: &dyn FileSystem, path: &Path, kind: TreeEntryKind, bytes: &[u8],
) -> Result<(), GitError> {
    if let Some(parent) = path.parent() {
        files.create_dir_all(parent).map_err(io_refusal(parent))?;
    }
    match kind {
        TreeEntryKind::ExecutableFile => files.write_whole_executable(path, bytes),
        TreeEntryKind::Link => files.write_link(path, bytes),
        _ => files.write_whole(path, bytes),
    }.map_err(io_refusal(path))
}
