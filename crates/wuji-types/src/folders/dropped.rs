use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dropped {
    Kept { branch: Option<String>, snapshot: Option<String> },
    Nothing,
    PartnerOf { folders: Vec<PathBuf> },
}
