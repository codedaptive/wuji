use crate::Memory;
use crate::Node;
use std::collections::BTreeMap;
use std::path::PathBuf;

impl Memory {
    pub fn tree(&self) -> BTreeMap<PathBuf, Node> {
        self.lock().tree.clone()
    }
}
