use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPathsCall {
    pub head_tree: Oid,
    pub tree: Oid,
}
