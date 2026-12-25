use std::path::Path;

use wuji_types::FolderError;

use super::not_a_folder;

pub(crate) fn checkout_refusal(path: &Path) -> FolderError {
    not_a_folder(path, "a Wuji checkout, which has no zone, request or attempt")
}
