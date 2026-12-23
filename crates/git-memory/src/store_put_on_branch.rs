use crate::store::Store;
use crate::{folder_head::FolderHead, impl_git_refs};
use std::path::Path;
use wuji_types::{GitError, OperationLabel};

impl Store {
    pub(crate) fn put_on_branch(
        &mut self, folder: &Path, full_ref: &str, label: Option<&OperationLabel>,
    ) -> Result<(), GitError> {
        impl_git_refs::full_ref(full_ref)?;
        if !self.refs.contains_key(full_ref) {
            return Err(GitError::refusal(vec![], format!("no such ref: {full_ref}")));
        }
        self.folder_mut(folder)?.head = FolderHead::Branch(full_ref.into());
        self.record_label(label);
        Ok(())
    }
}
