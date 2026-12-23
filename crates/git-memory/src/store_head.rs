use crate::store::Store;
use crate::folder_head::FolderHead;
use std::path::Path;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn head(&self, folder: &Path) -> Result<(Option<String>, Option<Oid>), GitError> {
        Ok(match &self.folder(folder)?.head {
            FolderHead::Branch(name) => (Some(name.clone()), self.refs.get(name).cloned()),
            FolderHead::Detached(id) => (None, Some(id.clone())),
        })
    }
}
