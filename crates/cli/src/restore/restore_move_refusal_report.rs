use std::path::{Path, PathBuf};

use super::restored_lines;
use crate::report::{ExitCode, Report};

pub fn restore_move_refusal_report(
    op_id: &str,
    moved: &[PathBuf],
    folder: &Path,
    refname: &str,
    why: &str,
    next: Option<&str>,
) -> Report {
    let mut lines = restored_lines(op_id, moved);
    lines.push(format!("the folder {} on {refname} could not move: {why}", folder.display()));
    Report {
        verb: "restore".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: None,
        next: next
            .unwrap_or(
                "clear what stops the folder's move, then repeat the same ccwuji restore command; the repeat \
                 finishes the move",
            )
            .to_string(),
        fields: Vec::new(),
    }
}
