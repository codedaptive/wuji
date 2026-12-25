use crate::{store::Store, valid_path::valid_path};
use std::path::PathBuf;
use wuji_types::{path_text, Oid, TreeEntryKind, TreeWithPathsAnswerError as Error, TreeWithPathsRefusal as Refusal};

impl Store {
    pub(crate) fn tree_with_paths_answered(
        &mut self, base: &Oid, from: &Oid, paths: &[PathBuf],
    ) -> Result<Oid, Error> {
        check_paths(paths)?;
        let mut entries = self.entries(base).map_err(Error::Git)?;
        for path in paths {
            let name = path_text(path).map_err(Error::Git)?;
            let source = self.entry(from, path).map_err(Error::Git)?;
            if matches!(source, Some((TreeEntryKind::Folder, _))) {
                return Err(Error::Refused(Refusal::FolderInFrom { path: path.clone() }));
            }
            if matches!(self.entry(base, path).map_err(Error::Git)?, Some((TreeEntryKind::Folder, _))) {
                return Err(Error::Refused(Refusal::FolderInBase { path: path.clone() }));
            }
            if let Some(entry) = source {
                entries.insert(name, entry);
            } else {
                entries.remove(&name);
            }
        }
        self.tree_of_entries(&entries.into_iter().collect::<Vec<_>>()).map_err(Error::Git)
    }
}

fn check_paths(paths: &[PathBuf]) -> Result<(), Error> {
    for path in paths {
        if !valid_path(&path_text(path).map_err(Error::Git)?) {
            return Err(Error::Refused(Refusal::Unusable { path: path.clone() }));
        }
        if let Some(inner) = paths.iter().find(|p| *p != path && p.starts_with(path)) {
            return Err(Error::Refused(Refusal::Overlap { folder: path.clone(), inner: inner.clone() }));
        }
    }
    Ok(())
}
