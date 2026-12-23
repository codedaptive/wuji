use crate::{covered::covered, object::Object, store::Store};
use std::{io, path::Path};
use wuji_api::FileSystem;
use wuji_types::{FolderMoveOutcome, GitError, Oid};

impl Store {
    pub(crate) fn folder_move_with_receipts(
        &mut self, files: &dyn FileSystem, folder: &Path, old: &Oid, new: &Oid, receipts: &dyn Fn(&Path) -> bool,
    ) -> Result<FolderMoveOutcome, GitError> {
        let mut plan = self.folder_move_plan(files, folder, old, new, receipts)?;
        for receipt in plan.receipts {
            remove(files, &folder.join(receipt))?;
        }
        if !plan.refused.is_empty() {
            return Ok(FolderMoveOutcome::Refused(plan.refused));
        }
        let sparse = self.folder(folder)?.sparse.as_deref();
        for (path, entry) in plan.writes {
            if covered(sparse, &path) {
                write_entry(self, files, &folder.join(&path), entry.as_ref())?;
            }
            match entry {
                Some(id) => { plan.index.insert(path, id); }
                None => { plan.index.remove(&path); }
            }
        }
        let next = self.tree_of_files(&plan.index.into_iter().collect::<Vec<_>>())?;
        self.folder_mut(folder)?.index = Some(next);
        Ok(FolderMoveOutcome::Moved)
    }
}

fn write_entry(store: &Store, files: &dyn FileSystem, path: &Path, entry: Option<&Oid>) -> Result<(), GitError> {
    let Some(id) = entry else { return remove(files, path) };
    let Object::Blob(bytes) = store.object(id)? else {
        return Err(GitError::refusal(vec![], format!("not a blob: {id}")));
    };
    if let Some(parent) = path.parent() {
        files.create_dir_all(parent).map_err(failure(parent))?;
    }
    files.write_whole(path, bytes).map_err(failure(path))
}

fn remove(files: &dyn FileSystem, path: &Path) -> Result<(), GitError> {
    match files.remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(failure(path)(error)),
        _ => Ok(()),
    }
}

fn failure(path: &Path) -> impl FnOnce(io::Error) -> GitError + '_ {
    |error| GitError::refusal(vec![], format!("{}: {error}", path.display()))
}
