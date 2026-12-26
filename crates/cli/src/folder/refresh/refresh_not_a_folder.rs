use std::path::Path;

use wuji_types::FolderError;

use verbs::folder::folder_error_owner;
use verbs::report::{next_word, ExitCode, Holder, Report};

pub(crate) fn refresh_not_a_folder(path: &Path, reason: &str) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "not-a-folder".to_string(),
        lines: vec![format!("{} is not a Wuji folder: {reason}", path.display()), "nothing changed".to_string()],
        owner: folder_error_owner(
            &FolderError::NotAFolder { path: path.to_path_buf(), reason: reason.to_string() },
            false,
            Holder::Request,
        ),
        next: format!(
            "ccwuji folder zone <zone> {} --actor <name> makes a zone folder there",
            next_word(&path.display().to_string())
        ),
        fields: Vec::new(),
    }
}
