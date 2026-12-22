use std::path::PathBuf;

use join::PartnerName;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderCommand {
    Zone { zone: String, path: PathBuf, start: Option<String> },
    Request { zone: String, request: String, path: PathBuf, paths: Vec<String>, partners: Vec<PartnerName> },
    Remove { path: PathBuf, drop: bool, force: bool },
    Refresh { path: PathBuf, partners: Vec<String> },
    Release { path: PathBuf },
    Widen { path: PathBuf, paths: Vec<String> },
    Narrow { path: PathBuf },
    Attempts { n: u32, dir: PathBuf },
    Keep { k: u32 },
    Drop,
}
