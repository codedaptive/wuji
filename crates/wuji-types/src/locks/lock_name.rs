#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockName {
    Join(String),
    Folder(String),
    Land,
    Rename,
    Folders,
    Oplog,
}
