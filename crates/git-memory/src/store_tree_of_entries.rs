use crate::{object::Object, store::Store, valid_path::valid_path};
use std::collections::BTreeMap;
use wuji_types::{GitError, Oid, TreeEntryKind};

impl Store {
    pub(crate) fn tree_of_entries(&mut self, entries: &[(String, (TreeEntryKind, Oid))]) -> Result<Oid, GitError> {
        let mut folders = BTreeMap::new();
        folders.insert("", BTreeMap::new());
        for (path, (kind, id)) in entries {
            let usable = valid_path(path) && match kind {
                TreeEntryKind::Folder => false,
                TreeEntryKind::NestedRepository => true,
                TreeEntryKind::File | TreeEntryKind::ExecutableFile | TreeEntryKind::Link => {
                    matches!(self.object(id)?, Object::Blob(_))
                }
            };
            if !usable {
                return Err(GitError::refusal(vec![], format!("invalid file: {path}")));
            }
            let (folder, name) = split(path);
            let held = folders.entry(folder).or_default();
            if held.insert(name.into(), (*kind, id.clone())).is_some() {
                return Err(GitError::refusal(vec![], format!("repeated file: {path}")));
            }
        }
        while let Some((path, held)) = folders.pop_last() {
            let id = self.insert(Object::Tree(held))?;
            if path.is_empty() {
                return Ok(id);
            }
            let (folder, name) = split(path);
            let parent = folders.entry(folder).or_default();
            if parent.insert(name.into(), (TreeEntryKind::Folder, id)).is_some() {
                return Err(GitError::refusal(vec![], format!("file and folder: {path}")));
            }
        }
        Err(GitError::refusal(vec![], "missing root tree"))
    }
}

fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}
