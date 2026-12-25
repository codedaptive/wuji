use std::path::PathBuf;

use crate::args::CutPartner;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderCommand {
    New { path: PathBuf, parent: String, branch: String, paths: Vec<String> },
    Zone { zone: String, path: PathBuf, start: Option<String> },
    Restart { zone: String, start: String },
    Request { zone: String, request: String, path: PathBuf, paths: Vec<String>, partners: Vec<CutPartner> },
    Remove { path: PathBuf, drop: bool, force: bool },
    Refresh { path: PathBuf, partners: Vec<String> },
    Release { path: PathBuf },
    Widen { path: PathBuf, paths: Vec<String> },
    Narrow { path: PathBuf },
    Attempts { n: u32, dir: PathBuf },
    Keep { k: u32 },
    Drop,
}
