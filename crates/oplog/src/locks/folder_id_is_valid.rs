use super::MAX_NAME_BYTES;

pub fn folder_id_is_valid(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_NAME_BYTES
        && !matches!(id, "." | "..")
        && id.chars().all(|c| c.is_ascii() && !c.is_ascii_control() && !matches!(c, '/' | '\\'))
}
