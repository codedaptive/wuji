use std::path::{Path, PathBuf};

use verbs::config::config_path;

pub fn legacy_merge_toml_path(common: &Path) -> PathBuf {
    config_path(common).with_extension("toml")
}
