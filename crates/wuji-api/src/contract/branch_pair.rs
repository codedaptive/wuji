use crate::contract::commit;
use crate::GitObjects;
use wuji_types::Oid;

pub(crate) fn branch_pair(g: &impl GitObjects, theirs: &[(&str, &[u8])]) -> (Oid, Oid, Oid) {
    let base = commit(g, &[("a", b"base\n")], &[], "base\n");
    let parents = std::slice::from_ref(&base);
    let left = commit(g, &[("a", b"left\n")], parents, "left\n");
    let right = commit(g, theirs, parents, "right\n");
    (base, left, right)
}
