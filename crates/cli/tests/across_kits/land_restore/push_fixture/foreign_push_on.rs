use super::{Prepared, MAIN};
use crate::land_restore::owed_ops::raw;
use wuji_api::GitObjects;
use wuji_types::Oid;

impl Prepared {
    pub fn foreign_push_on(&self, parent: &Oid) -> Oid {
        let tree = self.f.git.commit_info(parent).unwrap().tree;
        let next = self.f.git.commit_tree(&tree, std::slice::from_ref(parent), "external actor\n", None, None).unwrap();
        raw(&self.f, &["push", "--quiet", "origin", &format!("{next}:{MAIN}")]); next
    }
}
