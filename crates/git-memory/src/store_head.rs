use crate::{folder_head_pair::folder_head_pair, store::Store};
use std::path::Path;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn head(
        &self, folder: &Path, args: &[&str], stderr: &str,
    ) -> Result<(Option<String>, Option<Oid>), GitError> {
        match folder_head_pair(&self.folder(folder)?.head, &self.refs) {
            (None, None) => Err(GitError {
                args: args.iter().map(|arg| (*arg).into()).collect(),
                code: Some(128),
                stderr: stderr.into(),
            }),
            pair => Ok(pair),
        }
    }
}
