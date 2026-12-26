// codechi:test rit

use std::path::PathBuf;

use wuji_types::FolderError;

use super::rewrite_refusal;
use verbs::report::{ExitCode, Holder, Report};

#[test]
fn rewrite_refusal_refuses_a_not_a_folder_and_keeps_any_other_failure() {
    let lines = vec![
        "moved the folder /w/fix-1".to_string(),
        "the folder record of /w/fix-1 was not rewritten and the folder did not move: why".to_string(),
    ];
    let failed = Report {
        verb: "join".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: lines.clone(),
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    };
    let not_a_folder =
        || FolderError::NotAFolder { path: PathBuf::from("/w/fix-1"), reason: "it has no worktree".to_string() };
    let rows = [
        (
            Holder::Request,
            not_a_folder(),
            ExitCode::Refused,
            "refused",
            Some("this request"),
            "ask the zone coordinator for a new request folder",
        ),
        (
            Holder::Checkout,
            not_a_folder(),
            ExitCode::Refused,
            "refused",
            Some("this checkout"),
            "ask the zone coordinator for a new request folder",
        ),
        (
            Holder::Request,
            FolderError::NotSaved { path: PathBuf::from("/w/fix-1") },
            ExitCode::Failure,
            "failed",
            None,
            "repeat the same command",
        ),
    ];
    for (holder, error, exit, outcome, owner, next) in rows {
        assert_eq!(
            rewrite_refusal(failed.clone(), &error, holder),
            Report {
                verb: "join".to_string(),
                exit,
                outcome: outcome.to_string(),
                lines: lines.clone(),
                owner: owner.map(str::to_string),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{holder:?} {error:?}"
        );
    }
}
