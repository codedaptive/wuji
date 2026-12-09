//! One `--save-refuse` or `--receipts` pattern given to init.

/// `pattern` is non-empty and holds no line break (\n or \r); spaces and a leading `!` (negation) are allowed. Refused
/// otherwise, naming `flag` and the pattern.
pub(crate) fn check_save_pattern(flag: &str, pattern: &str) -> Result<(), String> {
    if pattern.is_empty() || pattern.contains(['\n', '\r']) {
        return Err(format!("{flag} pattern {pattern:?}: a pattern is non-empty with no line break"));
    }
    Ok(())
}
