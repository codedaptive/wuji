use crate::{Memory, Method};
use std::io;
use std::path::Path;

pub(crate) fn volume_of(memory: &Memory, path: &Path) -> io::Result<u64> {
    let mut state = memory.lock();
    state.check(Method::VolumeOf)?;
    state.volume(path)
}
