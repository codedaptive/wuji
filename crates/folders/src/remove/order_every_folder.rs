use wuji_types::{FolderKind, FolderRecord};

/// `folders` with attempts first, then requests, then zones; a stable sort, so folders of one kind keep the order
/// they came in. An attempt goes before its request and a request before its zone, so no folder is taken out while
/// one cut from it stands.
pub(crate) fn order_every_folder<T>(mut folders: Vec<(T, FolderRecord)>) -> Vec<(T, FolderRecord)> {
    folders.sort_by_key(|(_, record)| match record.kind {
        FolderKind::Attempt(_) => 0,
        FolderKind::Request => 1,
        FolderKind::Zone => 2,
    });
    folders
}
