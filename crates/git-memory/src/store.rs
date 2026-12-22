use crate::{object::Object, GitMemory};
use std::collections::BTreeMap;
use wuji_types::{GitError, Oid, OperationLabel, Version};

#[derive(Debug)]
pub(crate) struct Store {
    pub version: Version,
    pub objects: BTreeMap<Oid, Object>,
    pub refs: BTreeMap<String, Oid>,
    pub head: String,
    pub remotes: BTreeMap<String, GitMemory>,
    pub failures: Vec<(String, GitError)>,
    pub labels: Vec<OperationLabel>,
}
