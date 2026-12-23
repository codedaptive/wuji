use crate::{object::Object, store::Store};
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn blob_bytes(&self, id: &Oid) -> Result<&[u8], GitError> {
        match self.object(id)? {
            Object::Blob(bytes) => Ok(bytes),
            _ => Err(GitError::refusal(vec![], format!("not a blob: {id}"))),
        }
    }
}
