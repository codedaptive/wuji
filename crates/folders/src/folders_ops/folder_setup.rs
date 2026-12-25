use super::Folders;
use crate::make::FolderSetup;
use std::path::PathBuf;
use wuji_types::SweepEstimate;

pub(super) fn folder_setup<'a, G: ?Sized, L>(
    folders: &Folders<'a, G, L>, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String,
) -> FolderSetup<'a, G> {
    FolderSetup { git: folders.git, path, floor_bytes, sweep, fs: folders.fs, actor }
}
