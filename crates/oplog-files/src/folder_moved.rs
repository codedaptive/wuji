use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FolderMoved {
    pub folder: bool,
    pub files: Vec<PathBuf>,
    pub left_old: Vec<PathBuf>,
}
