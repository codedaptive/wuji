use std::path::Path;

use wuji_types::JoinRunError;

use crate::join::join_refusal_report;
use verbs::report::{with_moved_first, ExitCode, Holder, Report};

const VERB: &str = "resolve";

pub fn resolve_refusal_report(
    error: &JoinRunError,
    moved: Option<&str>,
    resolve: &str,
    holder: Holder,
    own: Option<&Path>,
) -> Report {
    let (lines, next) = match error {
        JoinRunError::NothingToResolve { .. } => {
            return Report {
                verb: VERB.to_string(),
                exit: ExitCode::Done,
                outcome: "nothing-to-resolve".to_string(),
                lines: with_moved_first(
                    moved,
                    vec!["no join is paused in this folder; nothing to resolve".to_string()],
                ),
                owner: None,
                next: "ccwuji join".to_string(),
                fields: Vec::new(),
            };
        }
        JoinRunError::StillMarked(files) => {
            let mut lines = vec![match moved {
                None => "conflict markers remain in these files; no commit was made and no ref moved:".to_string(),
                Some(m) => format!(
                    "conflict markers remain in these files; {m}; no other commit was made and no other ref moved:"
                ),
            }];
            lines.extend(files.iter().map(|file| {
                let numbers: Vec<String> = file.lines.iter().map(ToString::to_string).collect();
                format!("  {} (lines {})", file.path.display(), numbers.join(", "))
            }));
            return Report {
                verb: VERB.to_string(),
                exit: ExitCode::Conflict,
                outcome: "still-marked".to_string(),
                lines,
                owner: None,
                next: format!("fix the files, then {resolve}"),
                fields: Vec::new(),
            };
        }
        JoinRunError::StateStale { request_ref, expected, .. } => {
            (vec![error.to_string()], format!("put {request_ref} back at {expected}, then {resolve}"))
        }
        JoinRunError::ConflictedPathRefused { path: None, .. } => {
            (vec![error.to_string()], format!("fix what the reason says, then {resolve}"))
        }
        JoinRunError::ConflictedPathIsFolder { .. } | JoinRunError::ConflictedPathRefused { .. } => {
            (vec![error.to_string()], format!("put a file at that path, then {resolve}"))
        }
        JoinRunError::StateCorrupt { .. } => (
            vec![error.to_string(), "the file is kept".to_string()],
            "mend or remove that file by hand, then ccwuji join".to_string(),
        ),
        _ => return join_refusal_report(VERB, error, moved, holder, own),
    };
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: with_moved_first(moved, lines),
        owner: Some(holder.owner().to_string()),
        next,
        fields: Vec::new(),
    }
}
