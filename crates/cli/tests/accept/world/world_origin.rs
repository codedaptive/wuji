use std::path::PathBuf;

use super::World;

impl World {
    pub fn origin(&self) -> PathBuf {
        self.root.join("origin.git")
    }
}
