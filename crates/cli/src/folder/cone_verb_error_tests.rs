// codechi:test rit
//! cone_verb_error: NotAFolder routed to cone_not_a_folder (one zone-folder row; cone_not_a_folder_tests covers each
//! kind of record read), any other error as folder_error_report gives it.

use std::path::PathBuf;

use folders::plan::PlanError;
use folders::{FolderError, FolderKind};

use super::cone_verb_error;
use crate::report::{ExitCode, Report};

#[test]
fn cone_verb_error_answers_not_a_folder_by_kind_and_passes_the_rest_on() {
    let gone =
        || FolderError::NotAFolder { path: PathBuf::from("/w/cli"), reason: "git lists no worktree there".to_string() };
    let rows = [
        (
            gone(),
            FolderKind::Zone,
            "not-a-folder",
            "/w/cli is not a Wuji folder: git lists no worktree there",
            Some("the zone's coordinator"),
            "ask the zone coordinator to make the zone folder again",
        ),
        (
            FolderError::Plan(PlanError { reason: "path \"nope\" is not in the repository".to_string() }),
            FolderKind::Zone,
            "refused",
            "folder plan: path \"nope\" is not in the repository",
            None,
            "repeat with names and paths the folder plan takes",
        ),
    ];
    for (error, kind, outcome, why, owner, next) in rows {
        assert_eq!(
            cone_verb_error("widen", &error, &kind),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Refused,
                outcome: outcome.to_string(),
                lines: vec![why.to_string()],
                owner: owner.map(str::to_string),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{error:?} {kind:?}"
        );
    }
}
