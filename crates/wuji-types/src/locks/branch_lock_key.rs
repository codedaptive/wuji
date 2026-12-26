use super::MAX_NAME_BYTES;

pub fn branch_lock_key(name: &str) -> String {
    name.bytes()
        .take(MAX_NAME_BYTES)
        .map(|b| if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.') { char::from(b) } else { '_' })
        .collect()
}
