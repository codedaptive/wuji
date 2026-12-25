use crate::{object::Object, store::Store};
use std::collections::BTreeMap;
use wuji_types::{GitError, Oid, TreeEntryKind};

impl Store {
    pub(crate) fn entries(&self, tree: &Oid) -> Result<BTreeMap<String, (TreeEntryKind, Oid)>, GitError> {
        let mut found = BTreeMap::new();
        let mut pending = vec![(String::new(), self.tree_of(tree)?)];
        while let Some((prefix, id)) = pending.pop() {
            let Object::Tree(entries) = self.object(&id)? else {
                return Err(GitError::refusal(vec![], format!("not a tree: {id}")));
            };
            for (name, (kind, child)) in entries {
                if *kind == TreeEntryKind::Folder {
                    pending.push((format!("{prefix}{name}/"), child.clone()));
                } else {
                    found.insert(format!("{prefix}{name}"), (*kind, child.clone()));
                }
            }
        }
        Ok(found)
    }
}
