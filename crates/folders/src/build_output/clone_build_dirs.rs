use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::BuildDirClone;

pub fn clone_build_dirs(
    fs: &dyn FileSystem,
    parent: &Path,
    folder: &Path,
    build_dirs: &[String],
) -> Vec<BuildDirClone> {
    build_dirs.iter().map(|dir| fs.clone_tree(parent, folder, dir)).collect()
}
