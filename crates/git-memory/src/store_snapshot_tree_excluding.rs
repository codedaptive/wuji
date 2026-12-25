use crate::{
    covered::covered, in_cone::in_cone, object::Object, store::Store, under_folder_named::under_folder_named,
    valid_path::valid_path, walk_folder::walk_folder,
};
use std::{collections::BTreeSet, path::Path};
use wuji_api::FileSystem;
use wuji_types::{Exclude, GitError, Oid, TreeEntryKind};

impl Store {
    pub(crate) fn snapshot_tree_excluding(
        &mut self, files: &dyn FileSystem, folder: &Path, base: &Oid, excludes: &[Exclude],
    ) -> Result<Oid, GitError> {
        let state = self.folder(folder)?;
        let mut folder_names = Vec::new();
        let mut exact = BTreeSet::new();
        for exclude in excludes {
            let (Exclude::Folder(name) | Exclude::Path(name)) = exclude;
            if !valid_path(name) {
                return Err(GitError::refusal(vec![], format!("invalid exclude: {name}")));
            }
            match exclude {
                Exclude::Folder(_) => folder_names.push(name.clone()),
                Exclude::Path(_) => { exact.insert(name); }
            }
        }
        let ignored = state.ignored.clone();
        let held = self.entries(base)?;
        let mut result = held.clone();
        result.retain(|path, _| {
            !in_cone(state.sparse.as_deref(), path) || under_folder_named(&folder_names, path) || exact.contains(path)
        });
        for (path, (kind, bytes)) in walk_folder(files, folder, &self.nested_folders(folder), &folder_names)? {
            if exact.contains(&path) {
                continue;
            }
            if let std::collections::btree_map::Entry::Vacant(entry) = result.entry(path) {
                let before = held.get(entry.key());
                if before.is_none() && covered(Some(&ignored), entry.key()) {
                    continue;
                }
                let kind = match (kind, before) {
                    (None | Some(TreeEntryKind::File), Some((TreeEntryKind::Link, id)))
                        if self.blob_bytes(id)? == bytes.as_slice() => TreeEntryKind::Link,
                    (Some(kind), _) => kind,
                    (None, Some((TreeEntryKind::ExecutableFile, _))) => TreeEntryKind::ExecutableFile,
                    (None, _) => TreeEntryKind::File,
                };
                entry.insert((kind, self.insert(Object::Blob(bytes))?));
            }
        }
        self.tree_of_entries(&result.into_iter().collect::<Vec<_>>())
    }
}
