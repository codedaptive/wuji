//! moot_on: whether the MOOT-aware mode is on for this run (SPEC-cli 01, "The MOOT-aware mode").

use std::ffi::OsStr;

/// `env` is `CCWUJI_MOOT`: exactly "1" turns the mode on and exactly "0" off for the run; any other value, or none,
/// leaves the config's `moot` (on only when it is true).
pub fn moot_on(config_moot: Option<bool>, env: Option<&OsStr>) -> bool {
    match env.and_then(OsStr::to_str) {
        Some("1") => true,
        Some("0") => false,
        _ => config_moot == Some(true),
    }
}
