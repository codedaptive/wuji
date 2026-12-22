use crate::contract::tree;
use crate::GitObjects;
use wuji_types::Oid;

pub(crate) fn commit(g: &impl GitObjects, files: &[(&str, &[u8])], parents: &[Oid], message: &str) -> Oid {
    g.commit_tree(&tree(g, files), parents, message, None, None).unwrap()
}
