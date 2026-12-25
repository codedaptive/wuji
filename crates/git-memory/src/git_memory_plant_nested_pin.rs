use crate::GitMemory;
use std::path::{Path, PathBuf};
use wuji_types::{GitError, NestedPin, Oid};

impl GitMemory {
    pub fn plant_nested_pin(&self, folder: &Path, path: &str, commit: &Oid) -> Result<(), GitError> {
        let mut store = self.lock();
        let key = self.folder_key(&store, folder);
        let pins = &mut store.folder_mut(&key)?.pins;
        pins.retain(|pin| pin.path != Path::new(path));
        pins.push(NestedPin { path: PathBuf::from(path), commit: commit.clone() });
        Ok(())
    }
}
