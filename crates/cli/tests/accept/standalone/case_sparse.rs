use std::fs;
use crate::stage::git_out;
use super::{sparse_paths::sparse_paths, State};

pub fn case_sparse(state: &mut State<'_>) -> Result<String, String> {
    let work = state.work.clone();
    let parent = work.parent().ok_or("work has no parent")?;
    for name in ["a", "b"] {
        let branch = format!("work-{name}");
        let path = format!("../{name}");
        let edit = format!("edit/{name}");
        let allowed = format!("refs/heads/{branch}");
        let reply = state.command(&work, &["folder", "new", &path, "--parent", "main", "--branch", &branch, "--paths", &edit, "deps"], &[&allowed])?;
        if !reply.is(0, "made") { return Err(reply.saw); }
        let folder = parent.join(name);
        if !folder.join(".git").is_file() { return Err(format!("{} has no .git file", folder.display())); }
        let actual_branch = git_out(state.world, &folder, &["symbolic-ref", "--short", "HEAD"]);
        if actual_branch != branch { return Err(format!("{name} is on {actual_branch}, not {branch}")); }
        sparse_paths(state.world, &folder, name)?;
        let common = git_out(state.world, &folder, &["rev-parse", "--git-common-dir"]);
        if common.is_empty() { return Err("common directory could not be read".to_string()); }
        let common_path = folder.join(common);
        if fs::canonicalize(common_path).map_err(|e| e.to_string())? != fs::canonicalize(work.join(".git")).map_err(|e| e.to_string())? {
            return Err(format!("{name} has a different object store"));
        }
    }
    let objects = count_objects(parent)?;
    if objects != 1 { return Err(format!("found {objects} object directories, expected one")); }
    Ok("two sparse checkouts share the work repository".to_string())
}

fn count_objects(folder: &std::path::Path) -> Result<usize, String> {
    let mut count = 0;
    for entry in fs::read_dir(folder).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if !entry.file_type().map_err(|e| e.to_string())?.is_dir() { continue; }
        if entry.file_name() == "objects" { count += 1; }
        else { count += count_objects(&entry.path())?; }
    }
    Ok(count)
}
