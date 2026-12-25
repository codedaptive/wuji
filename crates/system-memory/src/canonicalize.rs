use crate::{canonical::canonical, Memory, Method};
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn canonicalize(memory: &Memory, path: &Path) -> io::Result<PathBuf> {
    let mut state = memory.lock();
    state.check(Method::Canonicalize)?;
    canonical(&state, path)
}
