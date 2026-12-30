use std::io::ErrorKind;
use std::path::Path;

use super::merge_toml_pairs;

pub fn read_legacy_merge_toml(path: &Path) -> Option<Result<Vec<(String, String)>, String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Some(merge_toml_pairs(&text)),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => Some(Err(error.to_string())),
    }
}
