use crate::{object::Object, sha1::sha1, store::Store};
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn insert(&mut self, object: Object) -> Result<Oid, GitError> {
        let kind = match object {
            Object::Blob(_) => "blob",
            Object::Tree(_) => "tree",
            Object::Commit(..) => "commit",
        };
        let bytes = object.bytes();
        let mut framed = format!("{kind} {}\0", bytes.len()).into_bytes();
        framed.extend(bytes);
        let id = Oid::parse(&sha1(framed))?;
        self.objects.insert(id.clone(), object);
        Ok(id)
    }
}
