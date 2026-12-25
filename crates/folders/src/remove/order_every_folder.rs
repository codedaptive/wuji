use wuji_types::FolderKind;

use super::ListedRecord;

pub(crate) fn order_every_folder<T>(mut folders: Vec<(T, ListedRecord)>) -> Vec<(T, ListedRecord)> {
    folders.sort_by_key(|(_, record)| match record {
        ListedRecord::Checkout(_) => 0,
        ListedRecord::Folder(folder) => match folder.kind {
            FolderKind::Attempt(_) => 0,
            FolderKind::Request => 1,
            FolderKind::Zone => 2,
        },
    });
    folders
}
