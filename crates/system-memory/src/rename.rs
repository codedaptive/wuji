use crate::move_tree::move_tree;
use crate::{Memory, Method};
use std::io;
use std::path::Path;

pub(crate) fn rename(memory: &Memory, from: &Path, to: &Path) -> io::Result<()> {
    let mut state = memory.lock();
    state.check(Method::Rename)?;
    move_tree(&mut state, from, to)
}
