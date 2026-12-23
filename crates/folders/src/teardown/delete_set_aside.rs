use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::FsEntryKind;

pub(crate) fn delete_set_aside(fs: &dyn FileSystem, path: &Path, file: &Path) -> Result<bool, String> {
    let deleted = match fs.entry(path).map_err(|e| e.to_string())? {
        Some(entry) if entry.kind == FsEntryKind::Folder => fs.remove_tree(path),
        Some(_) => fs.remove_file(path),
        None => Ok(false),
    }.map_err(|e| e.to_string())?;
    fs.remove_file(file)
        .map_err(|e| format!("its record file {} could not be removed: {e}", file.display()))?;
    Ok(deleted)
}
