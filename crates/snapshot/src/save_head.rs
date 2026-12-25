use wuji_types::SnapshotError;
use wuji_types::Oid;
use std::path::Path;

pub(crate) fn save_head(folder: &Path, head: (Option<String>, Option<Oid>)) -> Result<(String, Oid), SnapshotError> {
    match head {
        (_, None) => Err(SnapshotError::UnbornHead { folder: folder.to_path_buf() }),
        (None, Some(_)) => Err(SnapshotError::DetachedHead { folder: folder.to_path_buf() }),
        (Some(branch), Some(commit)) => Ok((branch, commit)),
    }
}
