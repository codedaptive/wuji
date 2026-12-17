use crate::{object::Object, store::Store};
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn tree_of(&self, id: &Oid) -> Result<Oid, GitError> {
        match self.object(id)? {
            Object::Tree(_) => Ok(id.clone()),
            Object::Commit(info, _) => Ok(info.tree.clone()),
            Object::Blob(_) => Err(GitError::refusal(vec![], format!("not a tree: {id}"))),
        }
    }
}
