//! resolve_in_next: the next step of a refusal while a zone is paused: resolve the pause in its zone folder.

use std::path::Path;

use crate::report::next_word;

/// `ccwuji resolve --actor <name> in <folder>`: resolve in a zone folder requires --actor (SPEC-cli 01, 03), so
/// the next carries the literal `<name>` placeholder right after the verb. The folder goes in as a fill-in word
/// (report::next_word), so the printed next shows it as one shell word and --json shows it raw.
pub(crate) fn resolve_in_next(folder: &Path) -> String {
    format!("ccwuji resolve --actor <name> in {}", next_word(&folder.display().to_string()))
}
