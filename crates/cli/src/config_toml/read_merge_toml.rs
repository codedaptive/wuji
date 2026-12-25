use std::io::ErrorKind;
use std::path::Path;

use verbs::config::config_path;

use super::merge_toml_pairs;

pub fn read_merge_toml(common: &Path) -> Option<Result<Vec<(String, String)>, String>> {
    match std::fs::read_to_string(config_path(common).with_extension("toml")) {
        Ok(text) => Some(merge_toml_pairs(&text)),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => Some(Err(error.to_string())),
    }
}
