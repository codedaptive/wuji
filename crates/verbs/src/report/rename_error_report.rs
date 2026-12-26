use wuji_types::{OplogError, RenameError};

use super::{failure_report, next_word, ExitCode, OutValue, Report};
use crate::lock::scoped_lock_report;

pub fn rename_error_report(verb: &str, error: &RenameError) -> Report {
    match error {
        RenameError::BothFolders { old, new } => Report {
            verb: verb.to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                format!("both store folders are there: {} and {}", old.display(), new.display()),
                "nothing changed".to_string(),
            ],
            owner: Some("this repository's Wuji store".to_string()),
            next: "keep the one in use and move the other out of the store by hand".to_string(),
            fields: vec![
                ("old_folder".to_string(), OutValue::Text(old.display().to_string())),
                ("new_folder".to_string(), OutValue::Text(new.display().to_string())),
            ],
        },
        RenameError::Lock(e) => scoped_lock_report(verb, e, "the old refs were not moved"),
        RenameError::FolderNotMoved { old } => failure_report(
            verb,
            &format!(
                "the old store folder {} is not moved yet, so the old refs were not moved; nothing changed",
                old.display()
            ),
        ),
        RenameError::Io { path, source } => {
            failure_report(verb, &format!("moving {} to its new name failed: {source}", path.display()))
        }
        RenameError::Oplog(OplogError::Mixed { op_id, refs, .. }) => {
            let first = refs.first().map_or("", |(one, _)| one.refname.as_str());
            Report {
                verb: verb.to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![format!("op {op_id} is open with its refs neither all moved nor all unmoved")],
                owner: None,
                next: format!(
                    "ask the operator to settle op {op_id} on {first} (ccwuji log --ref {} shows who moved it)",
                    next_word(first)
                ),
                fields: Vec::new(),
            }
        }
        RenameError::Oplog(OplogError::Lock(lock)) => scoped_lock_report(verb, lock, "the old refs were not moved"),
        RenameError::Oplog(_) => failure_report(verb, &error.to_string()),
    }
}
