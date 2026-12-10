//! refresh_not_a_folder: folder refresh's answer when the path it was given is no folder Wuji made.

use std::path::Path;

use crate::report::{next_word, ExitCode, Report};

/// Exit 3 "not-a-folder": nothing at `path` is a folder Wuji made, for `reason`; nothing changed. The next is
/// `ccwuji folder zone <zone> <path> --actor <name>`, which makes a zone folder there, the path going in as a fill-in
/// word (report::next_word), so the printed next shows it as one shell word and --json shows it raw.
pub(crate) fn refresh_not_a_folder(path: &Path, reason: &str) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "not-a-folder".to_string(),
        lines: vec![format!("{} is not a Wuji folder: {reason}", path.display()), "nothing changed".to_string()],
        owner: None,
        next: format!(
            "ccwuji folder zone <zone> {} --actor <name> makes a zone folder there",
            next_word(&path.display().to_string())
        ),
        fields: Vec::new(),
    }
}
