use crate::copy_build_dir::copy_build_dir;
use crate::{Memory, Method};
use std::path::Path;
use wuji_types::BuildDirClone;

pub(crate) fn clone_tree(memory: &Memory, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone {
    let mut state = memory.lock();
    if let Err(error) = state.check(Method::CloneTree) {
        return BuildDirClone::Refused { dir: dir.into(), why: error.to_string() };
    }
    copy_build_dir(&mut state, parent, folder, dir)
}
