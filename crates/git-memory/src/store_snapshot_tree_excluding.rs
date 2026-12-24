use crate::{
    covered::covered, in_cone::in_cone, object::Object, store::Store, under_folder_named::under_folder_named,
    valid_path::valid_path, walk_folder::walk_folder,
};
use std::{collections::BTreeSet, path::Path};
use wuji_api::FileSystem;
use wuji_types::{Exclude, GitError, Oid};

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
        let mut result = self.files(base)?;
        let held = result.keys().cloned().collect::<BTreeSet<_>>();
        result.retain(|path, _| {
            !in_cone(state.sparse.as_deref(), path) || under_folder_named(&folder_names, path) || exact.contains(path)
        });
        for (path, bytes) in walk_folder(files, folder, &self.nested_folders(folder), &folder_names)? {
            if exact.contains(&path) {
                continue;
            }
            if let std::collections::btree_map::Entry::Vacant(entry) = result.entry(path) {
                if !held.contains(entry.key()) && covered(Some(&ignored), entry.key()) {
                    continue;
                }
                entry.insert(self.insert(Object::Blob(bytes))?);
            }
        }
        self.tree_of_files(&result.into_iter().collect::<Vec<_>>())
    }
}
