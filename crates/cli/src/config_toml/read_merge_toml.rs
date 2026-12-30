use std::path::{Path, PathBuf};

use super::{
    legacy_merge_toml_path, merge_config_file, merge_toml_document, read_legacy_merge_toml, select_merge_toml,
};

pub fn read_merge_toml(common: &Path) -> (PathBuf, Option<Result<Vec<(String, String)>, String>>) {
    let legacy = legacy_merge_toml_path(common);
    let legacy_read = read_legacy_merge_toml(&legacy);
    let file = merge_config_file(common);
    select_merge_toml((legacy, legacy_read), (file.path().to_owned(), merge_toml_document(&file)))
}
