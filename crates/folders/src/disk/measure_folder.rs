use std::path::Path;
use wuji_api::FileSystem;

use super::FolderMeasure;
use crate::make::FolderError;
use crate::sweep::DEFAULT_BUILD_DIR;

pub(crate) fn measure_folder(fs: &dyn FileSystem, path: &Path) -> Result<FolderMeasure, FolderError> {
    let files = fs.measure_tree(path, &[".git", DEFAULT_BUILD_DIR])
        .map_err(|source| FolderError::Io { path: path.to_path_buf(), source })?;
    let build_path = path.join(DEFAULT_BUILD_DIR);
    let build = fs.measure_tree(&build_path, &[])
        .map_err(|source| FolderError::Io { path: build_path, source })?;
    Ok(FolderMeasure {
        files: files.bytes,
        build: build.bytes,
        newest: files.newest.max(build.newest),
    })
}
