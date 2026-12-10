//! resolve_in_next: the next step of a refusal while a zone is paused: cd to its zone folder and resolve there.

use std::path::Path;

use crate::report::next_word;

/// `cd <folder>, then ccwuji resolve --actor <name>`: a step that runs in another folder is reached by cd (SPEC-cli
/// 01 Output), and resolve in a zone folder requires --actor (SPEC-cli 01, 03), so the resolve carries the literal
/// `<name>` placeholder. The folder goes in as a fill-in word (report::next_word), so the printed next shows it as
/// one shell word and --json shows it raw.
pub(crate) fn resolve_in_next(folder: &Path) -> String {
    format!("cd {}, then ccwuji resolve --actor <name>", next_word(&folder.display().to_string()))
}
