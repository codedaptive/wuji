use std::fs;
use std::path::{Path, PathBuf};
use crate::world::World;
use crate::stage::git_out;
use super::cone_matches::cone_matches;

pub fn sparse_paths(world: &World, folder: &Path, own: &str) -> Result<(), String> {
    let output = git_out(world, folder, &["sparse-checkout", "list"]);
    let listed: Vec<_> = output.lines().map(str::to_string).collect();
    let mut files = Vec::new();
    walk(folder, folder, &mut files)?;
    cone_matches(&listed, &files, own)
}

fn walk(root: &Path, dir: &Path, files: &mut Vec<String>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path: PathBuf = entry.path();
        if path == root.join(".git") { continue; }
        if entry.file_type().map_err(|e| e.to_string())?.is_dir() { walk(root, &path, files)?; }
        else { files.push(path.strip_prefix(root).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/")); }
    }
    Ok(())
}
