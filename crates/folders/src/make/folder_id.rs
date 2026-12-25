use std::path::Path;

use super::not_a_folder;
use wuji_types::FolderError;

pub(crate) fn folder_id(admin_dir: &Path) -> Result<String, FolderError> {
    let name = admin_dir
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| not_a_folder(admin_dir, "the worktree admin directory has no UTF-8 name"))?;
    if wuji_types::folder_id_is_valid(name) {
        return Ok(name.to_owned());
    }
    Ok(format!("x-{:032x}", fnv1a_128(name)))
}

fn fnv1a_128(name: &str) -> u128 {
    let mut hash = 0x6c62272e07bb014262b821756295c58d_u128;
    for byte in name.bytes() {
        hash ^= u128::from(byte);
        hash = hash.wrapping_mul(0x0000000001000000000000000000013b);
    }
    hash
}
