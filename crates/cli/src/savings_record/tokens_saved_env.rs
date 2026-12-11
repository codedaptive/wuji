//! The run's answer for the "[ccwuji] tokens saved" line.

use std::ffi::OsStr;

/// What CCWUJI_TOKENS_SAVED says, kept pure so it is tested without setting the process's environment: `1` on,
/// `0` off; any other value, or none, does not answer (None).
pub fn tokens_saved_env(value: Option<&OsStr>) -> Option<bool> {
    match value?.to_str()? {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}
