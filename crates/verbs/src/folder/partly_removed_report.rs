use std::path::Path;

use wuji_types::FolderError;

use crate::report::{ExitCode, Report};

pub fn partly_removed_report(verb: &str, error: &FolderError, path: &Path) -> Report {
    let first = match error {
        FolderError::PartlyRemoved { left, .. } if left.is_empty() => format!(
            "{} was partly removed: git removed its worktree entry, and what it left there could not be listed",
            path.display()
        ),
        _ => error.to_string(),
    };
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![
            first,
            "its saved work is in its branch, but files git ignores or the snapshot leaves out are in no commit, and \
             some may be left there"
                .to_string(),
        ],
        owner: Some(format!("whoever holds files in {} open, or may delete them", path.display())),
        next: format!(
            "copy out of {} any file you still need, then delete it by hand (git no longer lists it as a worktree) and \
             run ccwuji sweep",
            path.display()
        ),
        fields: Vec::new(),
    }
}
