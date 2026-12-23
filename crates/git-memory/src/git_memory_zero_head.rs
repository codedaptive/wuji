use crate::{folder_head::FolderHead, GitMemory};
use std::path::Path;
use wuji_types::{GitError, Oid};

impl GitMemory {
    pub fn zero_head(&self, folder: &Path) -> Result<(), GitError> {
        let zero = Oid::parse("0000000000000000000000000000000000000000")?;
        self.lock().folder_mut(folder)?.head = FolderHead::Detached(zero);
        Ok(())
    }
}
