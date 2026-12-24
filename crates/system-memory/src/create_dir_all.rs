use crate::{Memory, Method};
use std::io;
use std::path::Path;

pub(crate) fn create_dir_all(memory: &Memory, path: &Path) -> io::Result<()> {
    let mut state = memory.lock();
    state.check(Method::CreateDirAll)?;
    let path = state.resolve(path, true)?;
    state.directories(&path)
}
