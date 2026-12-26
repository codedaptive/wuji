use crate::store::Store;
use std::path::Path;
use wuji_types::{EntryKind, Oid, TreeEntryError, TreeEntryKind};

impl Store {
    pub(crate) fn blob_at(&self, tree: &Oid, path: &Path) -> Result<Option<Oid>, TreeEntryError> {
        match self.entry(tree, path).map_err(TreeEntryError::Git)? {
            Some((TreeEntryKind::Folder, _)) => Err(TreeEntryError::NotABlob {
                path: path.to_owned(), kind: EntryKind::Tree,
            }),
            Some((TreeEntryKind::NestedRepository, _)) => Err(TreeEntryError::NotABlob {
                path: path.to_owned(), kind: EntryKind::Commit,
            }),
            Some((_, id)) => Ok(Some(id)),
            None => Ok(None),
        }
    }
}
