//! The rule for a zone or request name, which becomes one part of a branch name.

use wuji_types::{folder_id_is_valid, MAX_NAME_BYTES};

use super::PlanError;

pub(crate) fn check_name(what: &str, name: &str) -> Result<(), PlanError> {
    match name_fault(name) {
        None => Ok(()),
        Some(fault) => Err(PlanError {
            reason: format!("{what} name {name:?} {fault}"),
        }),
    }
}

fn name_fault(name: &str) -> Option<String> {
    if name.is_empty() {
        return Some("is empty".to_string());
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Some("holds a character other than ASCII letters, digits, '-', '_' or '.'".to_string());
    }
    if name.starts_with('.') || name.starts_with('-') {
        return Some("starts with '.' or '-'".to_string());
    }
    if name.contains("..") {
        return Some("holds \"..\"".to_string());
    }
    if name.ends_with(".lock") || name.ends_with('.') {
        return Some("ends with \".lock\" or '.'".to_string());
    }
    if !folder_id_is_valid(name) {
        return Some(format!("is over {MAX_NAME_BYTES} bytes"));
    }
    None
}
