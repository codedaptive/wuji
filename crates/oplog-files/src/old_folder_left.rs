use std::path::{Path, PathBuf};
use crate::{OLD_STORE_FOLDER, NEW_STORE_FOLDER};

pub fn old_folder_left(common: &Path) -> Option<PathBuf> {
    let old = common.join(OLD_STORE_FOLDER);
    (!common.join(NEW_STORE_FOLDER).exists() && old.is_dir()).then_some(old)
}
