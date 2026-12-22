use std::collections::BTreeMap;
use wuji_types::{CommitInfo, Oid, Person, TreeEntryKind};

#[derive(Clone, Debug)]
pub(crate) enum Object {
    Blob(Vec<u8>),
    Tree(BTreeMap<String, (TreeEntryKind, Oid)>),
    Commit(CommitInfo, Person),
}
