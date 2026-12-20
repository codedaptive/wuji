use crate::{object::Object, store::Store};
use wuji_types::{CommitInfo, GitError, Oid};

impl Store {
    pub(crate) fn commit_info(&self, id: &Oid) -> Result<&CommitInfo, GitError> {
        match self.object(id)? {
            Object::Commit(info, _) => Ok(info),
            _ => Err(GitError::refusal(vec![], format!("not a commit: {id}"))),
        }
    }
}
