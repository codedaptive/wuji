use crate::{object::Object, store::Store};
use std::collections::BTreeMap;
use wuji_types::{GitError, Oid};

impl Store {
    pub(crate) fn reachable(&self, root: Option<&Oid>) -> Result<BTreeMap<Oid, Object>, GitError> {
        let mut objects = BTreeMap::new();
        let mut pending: Vec<_> = root.into_iter().collect();
        while let Some(id) = pending.pop() {
            if objects.contains_key(id) {
                continue;
            }
            let object = self.object(id)?;
            match object {
                Object::Commit(info, _) => {
                    pending.push(&info.tree);
                    pending.extend(&info.parents);
                }
                Object::Tree(entries) => pending.extend(entries.values().map(|(_, child)| child)),
                Object::Blob(_) => {}
            }
            objects.insert(id.clone(), object.clone());
        }
        Ok(objects)
    }
}
