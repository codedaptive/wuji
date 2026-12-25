use std::path::Path;

use verbs::report::{next_word, ExitCode, Report};

pub fn gone_unsaved_report(path: &Path, owner: String) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!("{} is gone, and its last snapshot holds work its branch lacks", path.display()),
            "nothing changed".to_string(),
        ],
        owner: Some(owner),
        next: format!("ccwuji folder remove {} --drop --actor <name>", next_word(&path.display().to_string())),
        fields: Vec::new(),
    }
}
