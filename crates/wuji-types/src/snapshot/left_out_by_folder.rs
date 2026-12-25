use crate::BUILT_IN_FOLDERS;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

pub fn left_out_by_folder(paths: &[PathBuf], extra_folders: &[String]) -> Vec<PathBuf> {
    let names: Vec<Vec<&OsStr>> = BUILT_IN_FOLDERS
        .iter()
        .copied()
        .chain(extra_folders.iter().map(String::as_str))
        .map(|name| name.split('/').filter(|part| !part.is_empty()).map(OsStr::new).collect::<Vec<_>>())
        .filter(|parts| !parts.is_empty())
        .collect();
    let mut left_out: Vec<PathBuf> = Vec::new();
    for path in paths {
        if !left_out.contains(path) && names.iter().any(|name| under(path, name)) {
            left_out.push(path.clone());
        }
    }
    left_out
}

fn under(path: &Path, name: &[&OsStr]) -> bool {
    let mut parts: Vec<&OsStr> = path
        .components()
        .filter_map(|part| match part {
            Component::Normal(text) => Some(text),
            _ => None,
        })
        .collect();
    parts.pop();
    parts.windows(name.len()).any(|run| run == name)
}
