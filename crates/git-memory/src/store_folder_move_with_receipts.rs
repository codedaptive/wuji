use crate::{in_cone::in_cone, io_refusal::io_refusal, store::Store, write_file::write_file};
use std::{io, path::Path};
use wuji_api::FileSystem;
use wuji_types::{FolderMoveOutcome, GitError, Oid, TreeEntryKind};

impl Store {
    pub(crate) fn folder_move_with_receipts(
        &mut self, files: &dyn FileSystem, folder: &Path, old: &Oid, new: &Oid, receipts: &dyn Fn(&Path) -> bool,
    ) -> Result<FolderMoveOutcome, GitError> {
        if !self.folder(folder)?.unmerged.is_empty() {
            return Err(GitError {
                args: ["read-tree", "--no-sparse-checkout", "-n", "-m", "-u", "--end-of-options",
                    old.as_str(), new.as_str()].map(String::from).into(),
                code: Some(128),
                stderr: "fatal: You need to resolve your current index first".into(),
            });
        }
        let mut plan = self.folder_move_plan(files, folder, old, new, receipts)?;
        for receipt in plan.receipts {
            remove(files, &folder.join(receipt))?;
        }
        if !plan.refused.is_empty() {
            return Ok(FolderMoveOutcome::Refused(plan.refused));
        }
        let sparse = self.folder(folder)?.sparse.as_deref();
        for (path, entry) in plan.writes {
            if in_cone(sparse, &path) {
                write_entry(self, files, &folder.join(&path), entry.as_ref())?;
            }
            match entry {
                Some(entry) => { plan.index.insert(path, entry); }
                None => { plan.index.remove(&path); }
            }
        }
        let next = self.tree_of_entries(&plan.index.into_iter().collect::<Vec<_>>())?;
        self.folder_mut(folder)?.index = Some(next);
        Ok(FolderMoveOutcome::Moved)
    }
}

fn write_entry(
    store: &Store, files: &dyn FileSystem, path: &Path, entry: Option<&(TreeEntryKind, Oid)>,
) -> Result<(), GitError> {
    let Some((kind, id)) = entry else { return remove(files, path) };
    write_file(files, path, *kind, store.blob_bytes(id)?)
}

fn remove(files: &dyn FileSystem, path: &Path) -> Result<(), GitError> {
    match files.remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(io_refusal(path)(error)),
        _ => Ok(()),
    }
}
