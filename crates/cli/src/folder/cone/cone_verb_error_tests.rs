// codechi:test rit

use std::path::{Path, PathBuf};

use wuji_types::{FolderError, FolderKind, GitError, PlanError};

use super::cone_verb_error;
use verbs::report::{ExitCode, OutValue, Report};

#[test]
fn cone_verb_error_answers_not_a_folder_by_kind_and_passes_the_rest_on() {
    let gone =
        || FolderError::NotAFolder { path: PathBuf::from("/w/cli"), reason: "git lists no worktree there".to_string() };
    let rows = [
        (
            gone(),
            Some(FolderKind::Zone),
            "not-a-folder",
            "/w/cli is not a Wuji folder: git lists no worktree there",
            Some("the zone's coordinator"),
            "ask the zone coordinator to make the zone folder again",
            Vec::new(),
        ),
        (
            gone(),
            None,
            "not-a-folder",
            "/w/cli is not a Wuji folder: git lists no worktree there",
            Some("whoever gave the path"),
            "give ccwuji folder widen a folder Wuji made",
            Vec::new(),
        ),
        (
            FolderError::Plan(PlanError { reason: "path \"nope\" is not in the repository".to_string() }),
            Some(FolderKind::Zone),
            "refused",
            "folder plan: path \"nope\" is not in the repository",
            None,
            "repeat with names and paths the folder plan takes",
            Vec::new(),
        ),
        (
            FolderError::Git(GitError::no_folder(Path::new("/w/cli"))),
            Some(FolderKind::Zone),
            "folder-gone",
            "no folder at /w/cli; nothing changed",
            Some("whoever gave the folder"),
            "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand",
            vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
        ),
    ];
    for (error, kind, outcome, why, owner, next, fields) in rows {
        assert_eq!(
            cone_verb_error("widen", &error, Path::new("/w/cli"), kind.as_ref()),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Refused,
                outcome: outcome.to_string(),
                lines: vec![why.to_string()],
                owner: owner.map(str::to_string),
                next: next.to_string(),
                fields,
            },
            "{error:?} {kind:?}"
        );
    }
}
