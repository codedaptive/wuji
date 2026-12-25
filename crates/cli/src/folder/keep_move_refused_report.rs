//! The report of `ccwuji folder keep <k>` when the request folder's move is refused after keep's op moved the request
//! branch (SPEC-cli 05 keep row), in the shape of join's move_refusal_report: what keep did first, then the files in
//! the way.

use folders::FolderError;
use wuji_types::Oid;

use super::{folder_error_report, OWN_FOLDER_OWNER};
use crate::report::{ExitCode, Report};

/// Files in the way (MoveRefused) are exit 3 "refused", owned by this request's folder. Lines: the request branch's
/// move from `old` to `new` (full commit ids; as kept before when `finished`, the repeat that found keep's op through
/// pending_keep_move); the files in the way, one per line; that the branch already stands at attempt `k`'s tip, so a
/// repeat of the keep finishes the move. Next: move those files, then keep `k` again. Every other error is
/// folder_error_report("keep").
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
        owner: Some(OWN_FOLDER_OWNER.to_string()),
        next: format!("move those files out of the way, then ccwuji folder keep {k}"),
        fields: Vec::new(),
    }
}
