use std::path::Path;

use wuji_types::JoinRunError;

use super::{ask_coordinator_next, restore_why};
use crate::join::join_run_git_error;
use verbs::report::{git_folder_gone, ExitCode, Holder, Report};

pub fn restore_check_report(error: &JoinRunError, holder: Holder, own: Option<&Path>) -> Report {
    let gone =
        own.zip(join_run_git_error(error)).and_then(|(own, git)| git_folder_gone("undo", git, own, Vec::new()));
    if let Some(report) = gone {
        return report;
    }
    let refused = |next: &str| (ExitCode::Refused, "refused", next.to_string());
    let failed = (ExitCode::Failure, "failed", "repeat the same command".to_string());
    let (exit, outcome, next) = match error {
        JoinRunError::NotAResolveOp { .. } => refused("change the files, ccwuji save, then ccwuji join"),
        JoinRunError::RecordedStateCorrupt { op_id, .. } => refused(&ask_coordinator_next(op_id, holder)),
        JoinRunError::StatePresent { .. } => refused("ccwuji status"),
        JoinRunError::StateCorrupt { .. } => refused("mend or remove that file by hand, then ccwuji undo"),
        JoinRunError::StateRead { .. }
        | JoinRunError::Git(_)
        | JoinRunError::RestoreStale { .. }
        | JoinRunError::StateWrite { .. }
        | JoinRunError::StatePath(_)
        | JoinRunError::Replay(_)
        | JoinRunError::Oplog(_)
        | JoinRunError::ZoneMissing(_)
        | JoinRunError::RequestMissing(_)
        | JoinRunError::Unrelated { .. }
        | JoinRunError::OpFailed(_)
        | JoinRunError::OpRepeated(_)
        | JoinRunError::NothingToResolve { .. }
        | JoinRunError::StillMarked(_)
        | JoinRunError::StateStale { .. }
        | JoinRunError::StateRemove { .. }
        | JoinRunError::FileRead { .. }
        | JoinRunError::ConflictedPathIsFolder { .. }
        | JoinRunError::ConflictedPathRefused { .. } => failed,
    };
    let mut lines = restore_why(error);
    lines.push("nothing was changed".to_string());
    Report {
        verb: "undo".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines,
        owner: None,
        next,
        fields: Vec::new(),
    }
}
