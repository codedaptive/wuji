use std::fmt::Display;
use std::path::Path;

pub fn clone_folder_not_opened(folder: &Path, why: impl Display) -> String {
    format!("could not open {}: {why}; nothing copied", folder.display())
}
