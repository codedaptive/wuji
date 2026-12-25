use crate::{folder_head::FolderHead, GitMemory};
use std::path::Path;
use wuji_types::{GitError, Oid};

impl GitMemory {
    pub fn zero_head(&self, folder: &Path) -> Result<(), GitError> {
        let zero = Oid::parse("0000000000000000000000000000000000000000")?;
        let mut store = self.lock();
        let key = self.folder_key(&store, folder);
        store.folder_mut(&key)?.head = FolderHead::Detached(zero);
        Ok(())
    }
}
