use crate::{object::Object, store::Store, valid_path::valid_path};
use std::collections::BTreeMap;
use wuji_types::{GitError, Oid, TreeEntryKind};

impl Store {
    pub(crate) fn tree_of_files(&mut self, files: &[(String, Oid)]) -> Result<Oid, GitError> {
        let mut folders = BTreeMap::new();
        folders.insert("", BTreeMap::new());
        for (path, id) in files {
            if !valid_path(path) || !matches!(self.object(id)?, Object::Blob(_)) {
                return Err(GitError::refusal(vec![], format!("invalid file: {path}")));
            }
            let (folder, name) = split(path);
            let entries = folders.entry(folder).or_default();
            if entries.insert(name.into(), (TreeEntryKind::File, id.clone())).is_some() {
                return Err(GitError::refusal(vec![], format!("repeated file: {path}")));
            }
        }
        while let Some((path, entries)) = folders.pop_last() {
            let id = self.insert(Object::Tree(entries))?;
            if path.is_empty() {
                return Ok(id);
            }
            let (folder, name) = split(path);
            let entries = folders.entry(folder).or_default();
            if entries.insert(name.into(), (TreeEntryKind::Folder, id)).is_some() {
                return Err(GitError::refusal(vec![], format!("file and folder: {path}")));
            }
        }
        Err(GitError::refusal(vec![], "missing root tree"))
    }
}

fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}
