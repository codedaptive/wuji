use crate::{object::Object, store::Store, valid_path::valid_path};
use std::path::Path;
use wuji_types::{path_text, GitError, Oid, TreeEntryKind};

impl Store {
    pub(crate) fn entry(&self, tree: &Oid, path: &Path) -> Result<Option<(TreeEntryKind, Oid)>, GitError> {
        let path = path_text(path)?;
        if !valid_path(&path) {
            return Err(GitError::refusal(vec![], format!("invalid path: {path}")));
        }
        let mut id = self.tree_of(tree)?;
        let mut kind = TreeEntryKind::Folder;
        for part in path.split('/') {
            let Object::Tree(entries) = self.object(&id)? else { return Ok(None) };
            let Some(entry) = entries.get(part) else { return Ok(None) };
            (kind, id) = entry.clone();
        }
        Ok(Some((kind, id)))
    }
}
