use crate::contract::{commit, create_ref};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::Oid;

pub(crate) fn checkout(g: &(impl GitRepo + GitFolder + GitObjects + GitRefs)) -> Oid {
    let id = commit(g, &[("a", b"base\n")], &[], "base\n");
    create_ref(g, "refs/heads/main", &id);
    g.write_blob_paths(g.repo(), &id, &["a".into()]).unwrap();
    id
}
