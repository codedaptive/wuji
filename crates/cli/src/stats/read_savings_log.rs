//! The text of the user's savings record, for `ccwuji stats`. It reads a file, so read_savings_log_tests names the
//! binary test that covers it.

use std::fs;

use crate::home::home_dir;
use crate::savings_record::user_dir;

/// `savings.jsonl` in `$XDG_STATE_HOME/ccwuji/`, or `$HOME/.local/state/ccwuji/` (SPEC-cli 01). No folder to look
/// in, no file, or a file that cannot be read as text is "": the section never fails the verb (SPEC-cli 05).
pub fn read_savings_log() -> String {
    user_dir(std::env::var_os("XDG_STATE_HOME").as_deref(), home_dir().as_deref(), ".local/state")
        .and_then(|dir| fs::read_to_string(dir.join("savings.jsonl")).ok())
        .unwrap_or_default()
}
