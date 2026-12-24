use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::{EntryFacts, FsEntryKind};

use super::chain_hook_names::chain_hook_names;
use super::GuardError;

pub(crate) fn list_chain_hooks(fs: &dyn FileSystem, dir: &Path) -> Result<Vec<&'static str>, GuardError> {
    let Some(entries) = fs.list(dir).map_err(|error| GuardError::Io { path: dir.to_path_buf(), error })? else {
        return Ok(Vec::new());
    };
    let files: Vec<String> = entries
        .iter()
        .filter_map(|name| name.to_str())
        .filter(|name| is_file(fs, &dir.join(name)))
        .map(str::to_string)
        .collect();
    Ok(chain_hook_names(&files))
}

fn is_file(fs: &dyn FileSystem, path: &Path) -> bool {
    match fs.entry(path) {
        Ok(Some(EntryFacts { kind: FsEntryKind::File, .. })) => true,
        Ok(Some(EntryFacts { kind: FsEntryKind::Link, .. })) => {
            matches!(fs.entry(&fs.realpath_forgiving(path)), Ok(Some(EntryFacts { kind: FsEntryKind::File, .. })))
        }
        _ => false,
    }
}
