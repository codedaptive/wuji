use crate::store::Store;
use crate::valid_path::valid_path;
use std::path::Path;
use wuji_types::{path_text, GitError, Oid, PathKind, TreeEntryKind};

impl Store {
    pub(crate) fn path_kind(&self, tree: &Oid, path: &Path) -> Result<Option<PathKind>, GitError> {
        let text = path_text(path)?;
        if text.is_empty() || text.ends_with('/') || text.contains('\0') {
            return Err(GitError::refusal(vec![], format!("invalid path: {text}")));
        }
        if !valid_path(&text) {
            return Ok(None);
        }
        Ok(self.entry(tree, path)?.map(|(kind, _)| match kind {
            TreeEntryKind::Folder => PathKind::Folder,
            TreeEntryKind::NestedRepository => PathKind::Gitlink,
            TreeEntryKind::File | TreeEntryKind::ExecutableFile | TreeEntryKind::Link => PathKind::File,
        }))
    }
}
