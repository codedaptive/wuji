use crate::{Memory, Method, Node};
use std::io;
use std::path::Path;

pub(crate) fn write_new(memory: &Memory, path: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<()> {
    let mut state = memory.lock();
    state.check(Method::WriteNew)?;
    let path = state.new_path(path)?;
    state.tree.insert(path, Node::File(bytes.to_vec(), 0, i64::from(mode.unwrap_or_default())));
    Ok(())
}
