use std::path::Path;

use wuji_types::FolderError;

pub(crate) fn checkout_refusal(path: &Path) -> FolderError {
    FolderError::CheckoutFolder { path: path.to_path_buf() }
}
