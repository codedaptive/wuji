//! release_paths_refused_next: the next of a release whose save the rule refused at some paths.

use std::path::Path;

use crate::report::next_word;

/// `have the request's agent save those paths or take them out, then ccwuji folder release <folder> --actor <name>`,
/// the folder going in as a fill-in word (report::next_word), so the printed next shows it as one shell word and
/// --json shows it raw.
pub(crate) fn release_paths_refused_next(folder: &Path) -> String {
    format!(
        "have the request's agent save those paths or take them out, then ccwuji folder release {} --actor <name>",
        next_word(&folder.display().to_string())
    )
}
