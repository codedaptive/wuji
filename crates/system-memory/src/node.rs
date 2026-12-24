use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    File(Vec<u8>, u64, i64),
    Folder(u64),
    Link(PathBuf, u64),
}
