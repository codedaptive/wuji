use crate::{Memory, Method, Node};
use std::io;
use std::path::Path;

pub(crate) fn create_dir(memory: &Memory, path: &Path) -> io::Result<()> {
    let mut state = memory.lock();
    state.check(Method::CreateDir)?;
    let path = state.new_path(path)?;
    state.tree.insert(path, Node::Folder(0));
    Ok(())
}
