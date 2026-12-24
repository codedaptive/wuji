use wuji_types::{CommitInfo, Oid};

pub(crate) fn same_squash(prior: &CommitInfo, tree: &Oid, parent: &Oid, message: &str) -> bool {
    &prior.tree == tree && prior.parents.as_slice() == std::slice::from_ref(parent) && prior.message == message
}
