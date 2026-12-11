//! Shared set-aside file and sibling fixtures.
use std::{fs, path::{Path, PathBuf}};

pub fn set_aside_files(common: &Path) -> Vec<PathBuf> {
    let dir = common.join("wuji/set-aside");
    if !dir.exists() { return vec![]; }
    fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path()).collect()
}

pub fn siblings(folder: &Path) -> Vec<PathBuf> {
    let prefix = format!(".{}.wuji-set-aside.", folder.file_name().unwrap().to_string_lossy());
    fs::read_dir(folder.parent().unwrap()).unwrap().map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().unwrap().to_string_lossy().starts_with(&prefix)).collect()
}
