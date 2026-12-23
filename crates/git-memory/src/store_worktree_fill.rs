use crate::{covered::covered, object::Object, store::Store};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn worktree_fill(&mut self, files: &dyn FileSystem, folder: &Path) -> Result<(), GitError> {
        let Some(commit) = self.head(folder)?.1 else { return Ok(()) };
        let tree = self.commit_info(&commit)?.tree.clone();
        write_tree(self, files, folder, &tree, self.folder(folder)?.sparse.as_deref())?;
        self.folder_mut(folder)?.index = Some(tree);
        Ok(())
    }
}

pub(super) fn write_tree(
    store: &Store, files: &dyn FileSystem, folder: &Path, tree: &Oid, sparse: Option<&[String]>,
) -> Result<(), GitError> {
    let mut writes = Vec::new();
    for (name, id) in store.files(tree)? {
        if !covered(sparse, &name) {
            continue;
        }
        let Object::Blob(bytes) = store.object(&id)? else {
            return Err(GitError::refusal(vec![], format!("not a blob: {id}")));
        };
        writes.push((folder.join(name), bytes));
    }
    let mkdir = |dir: &Path| files.create_dir_all(dir)
        .map_err(|error| GitError::refusal(vec![], format!("{}: {error}", dir.display())));
    mkdir(folder)?;
    for (path, bytes) in writes {
        if let Some(parent) = path.parent().filter(|parent| *parent != folder) {
            mkdir(parent)?;
        }
        files.write_whole(&path, bytes)
            .map_err(|error| GitError::refusal(vec![], format!("{}: {error}", path.display())))?;
    }
    Ok(())
}
