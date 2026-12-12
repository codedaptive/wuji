use std::path::Path;

use super::FolderError;

pub(crate) fn folder_id(admin_dir: &Path) -> Result<String, FolderError> {
    let name = admin_dir
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| FolderError::NotAFolder {
            path: admin_dir.to_path_buf(),
            reason: "the worktree admin directory has no UTF-8 name".to_string(),
        })?;
    if folder_id_is_valid(name) {
        return Ok(name.to_owned());
    }
    Ok(format!("x-{:032x}", fnv1a_128(name)))
}

fn folder_id_is_valid(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 100
        && !matches!(id, "." | "..")
        && id.chars().all(|c| c.is_ascii() && !c.is_ascii_control() && !matches!(c, '/' | '\\'))
}

fn fnv1a_128(name: &str) -> u128 {
    let mut hash = 0x6c62272e07bb014262b821756295c58d_u128;
    for byte in name.bytes() {
        hash ^= u128::from(byte);
        hash = hash.wrapping_mul(0x0000000001000000000000000000013b);
    }
    hash
}
