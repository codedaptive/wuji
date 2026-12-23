use crate::built_in_folders::BUILT_IN_FOLDERS;
use crate::refused_file::RefusedFile;
use crate::snapshot_error::SnapshotError;
use wuji_types::{path_text, Exclude};

pub(crate) fn folder_excludes(folders: &[String], refused: &[RefusedFile]) -> Result<Vec<Exclude>, SnapshotError> {
    let mut excludes: Vec<Exclude> = BUILT_IN_FOLDERS.iter().map(|name| Exclude::Folder(name.to_string())).collect();
    for name in folders {
        let folder = Exclude::Folder(name.clone());
        if !excludes.contains(&folder) {
            excludes.push(folder);
        }
    }
    for file in refused {
        let path = path_text(&file.path).map_err(|_| SnapshotError::PathNotUtf8 { path: file.path.clone() })?;
        excludes.push(Exclude::Path(path));
    }
    Ok(excludes)
}
