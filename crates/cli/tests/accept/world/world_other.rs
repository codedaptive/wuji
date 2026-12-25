use std::path::PathBuf;

use super::World;

impl World {
    pub fn other(&self) -> PathBuf {
        self.root.join("other")
    }
}
