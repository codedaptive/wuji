use wuji_types::Oid;

#[derive(Clone, Debug)]
pub(crate) enum FolderHead {
    Branch(String),
    Detached(Oid),
}
