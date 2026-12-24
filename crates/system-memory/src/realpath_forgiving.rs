use crate::canonical::canonical;
use crate::Memory;
use std::path::{Path, PathBuf};

pub(crate) fn realpath_forgiving(memory: &Memory, path: &Path) -> PathBuf {
    let state = memory.lock();
    wuji_types::realpath_forgiving(path, |p| canonical(&state, p))
}
