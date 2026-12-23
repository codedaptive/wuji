use crate::support::Fixture;
use std::path::{Path, PathBuf};
use wuji_api::FileSystem;

pub fn set_aside_files(f: &Fixture) -> Vec<PathBuf> {
    let dir = f.common.join("wuji/set-aside");
    f.files.list(&dir).unwrap().unwrap_or_default().into_iter().map(|name| dir.join(name)).collect()
}

pub fn siblings(f: &Fixture, folder: &Path) -> Vec<PathBuf> {
    let prefix = format!(".{}.wuji-set-aside.", folder.file_name().unwrap().to_string_lossy());
    let dir = folder.parent().unwrap();
    f.files.list(dir).unwrap().unwrap().into_iter().filter(|name| name.to_string_lossy().starts_with(&prefix))
        .map(|name| dir.join(name)).collect()
}
