use wuji_api::FileSystem;
use crate::file_markers::file_markers;
use crate::JoinRunError;
use crate::MarkedFile;
use wuji_types::FsEntryKind;
use std::path::{Path, PathBuf};

pub fn read_marked_files(fs: &dyn FileSystem, folder: &Path, files: &[PathBuf]) -> Result<Vec<MarkedFile>, JoinRunError> {
    files
        .iter()
        .map(|file| {
            let path = folder.join(file);
            let is_folder = fs.entry(&path).ok().flatten().is_some_and(|facts| facts.kind == FsEntryKind::Folder);
            let lines = file_markers(is_folder, || fs.read(&path).map(Option::unwrap_or_default))
                .map_err(|source| JoinRunError::FileRead { path, source })?;
            Ok(MarkedFile { path: file.clone(), lines })
        })
        .collect()
}
