use crate::{Memory, Method, Node};
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn append_line(memory: &Memory, path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut state = memory.lock();
    state.check(Method::AppendLine)?;
    let path = state.resolve(path, true)?;
    state.parents(&path)?;
    let Node::File(data, _, _) = state.tree.entry(path).or_insert_with(|| Node::File(Vec::new(), 0, 0)) else {
        return Err(ErrorKind::IsADirectory.into());
    };
    if !data.is_empty() && !data.ends_with(b"\n") {
        data.push(b'\n');
    }
    data.extend_from_slice(bytes);
    data.push(b'\n');
    Ok(())
}
