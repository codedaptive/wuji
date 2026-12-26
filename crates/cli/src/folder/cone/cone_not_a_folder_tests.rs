// codechi:test rit
//! cone_not_a_folder: exit 3 not-a-folder with the path and reason; no record read is owned by whoever gave the path
//! with the next naming the sub-verb, a request or attempt record by this request with the new-request-folder next,
//! a zone record by the zone's coordinator with the next to have the zone folder made again.

use std::path::Path;

use wuji_types::FolderKind;

use super::cone_not_a_folder;
use verbs::report::{ExitCode, Report};

#[test]
fn cone_not_a_folder_words_the_path_by_the_kind_of_record_read() {
    let rows = [
        ("widen", None, "whoever gave the path", "give ccwuji folder widen a folder Wuji made"),
        ("narrow", None, "whoever gave the path", "give ccwuji folder narrow a folder Wuji made"),
        ("widen", Some(FolderKind::Request), "this request", "ask the zone coordinator for a new request folder"),
        ("narrow", Some(FolderKind::Attempt(1)), "this request", "ask the zone coordinator for a new request folder"),
        (
            "widen",
            Some(FolderKind::Zone),
            "the zone's coordinator",
            "ask the zone coordinator to make the zone folder again",
        ),
    ];
    for (sub, kind, owner, next) in rows {
        assert_eq!(
            cone_not_a_folder(sub, Path::new("/w/fix-1"), "a worktree with no Wuji folder record", kind.as_ref()),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Refused,
                outcome: "not-a-folder".to_string(),
                lines: vec!["/w/fix-1 is not a Wuji folder: a worktree with no Wuji folder record".to_string()],
                owner: Some(owner.to_string()),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{sub} {kind:?}"
        );
    }
}
