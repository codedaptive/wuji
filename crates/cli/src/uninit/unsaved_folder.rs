use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsavedFolder {
    pub path: PathBuf,
    pub kind: folders::FolderKind,
}
