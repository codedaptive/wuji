use crate::{object::Object, store::Store};
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn object(&self, id: &Oid) -> Result<&Object, GitError> {
        self.objects.get(id).ok_or_else(|| GitError::refusal(vec![], format!("unknown object: {id}")))
    }
}
