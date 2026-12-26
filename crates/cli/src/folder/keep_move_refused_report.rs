use wuji_types::{FolderError, Oid};

use super::folder_error_report;
use verbs::report::{ExitCode, Holder, Report};

pub fn keep_move_refused_report(k: u32, old: &Oid, new: &Oid, finished: bool, error: &FolderError) -> Report {
    let FolderError::MoveRefused { paths, .. } = error else {
        return folder_error_report("keep", error);
    };
    let (old, new) = (old.as_str(), new.as_str());
    let mut lines = vec![
        if finished {
            format!("attempt {k} was kept before: the request branch had moved from {old} to {new}")
        } else {
            format!("kept attempt {k}: the request branch moved from {old} to {new}; the attempt folders are removed")
        },
        "the request folder could not move; these files stand in the way:".to_string(),
    ];
    lines.extend(paths.iter().map(|path| format!("  {}", path.display())));
    lines.push(format!(
        "the request branch already stands at attempt {k}'s tip; ccwuji folder keep {k} finishes the move"
    ));
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: Some(Holder::Request.folder_owner().to_string()),
        next: format!("move those files out of the way, then ccwuji folder keep {k}"),
        fields: Vec::new(),
    }
}
