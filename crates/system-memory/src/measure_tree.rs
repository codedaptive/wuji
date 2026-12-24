use crate::measure_nodes::measure_nodes;
use crate::{Memory, Method};
use std::io;
use std::path::Path;
use wuji_types::TreeSize;

pub(crate) fn measure_tree(memory: &Memory, path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
    let mut state = memory.lock();
    state.check(Method::MeasureTree)?;
    measure_nodes(&mut state, path, skip)
}
