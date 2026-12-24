use crate::{Memory, Method};
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn free_bytes(memory: &Memory, path: &Path) -> io::Result<u64> {
    let mut state = memory.lock();
    state.check(Method::FreeBytes)?;
    if path.as_os_str().as_encoded_bytes().contains(&0) {
        return Err(ErrorKind::InvalidInput.into());
    }
    Ok(state.free.get(&state.volume(path)?).copied().unwrap_or(u64::MAX))
}
