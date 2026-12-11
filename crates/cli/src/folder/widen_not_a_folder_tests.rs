//! widen_not_a_folder: exit 3 not-a-folder; a request or attempt folder owned by this request with the
//! new-request-folder next, any other path owned by whoever gave it with the next to give widen a folder Wuji made.

use std::path::Path;

use super::widen_not_a_folder;
use crate::report::{ExitCode, Report};

#[test]
fn widen_not_a_folder_words_an_own_folder_and_any_other_path() {
    let rows = [
        (
            true,
            "/w/fix-1 is not a Wuji folder: a worktree with no Wuji folder record",
            "this request",
            "ask the zone coordinator for a new request folder",
        ),
        (
            false,
            "/w/fix-1 is not a Wuji folder: a worktree with no Wuji folder record",
            "whoever gave the path",
            "give ccwuji folder widen a folder Wuji made",
        ),
    ];
    for (own, line, owner, next) in rows {
        assert_eq!(
            widen_not_a_folder(Path::new("/w/fix-1"), "a worktree with no Wuji folder record", own),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Refused,
                outcome: "not-a-folder".to_string(),
                lines: vec![line.to_string()],
                owner: Some(owner.to_string()),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "own {own}"
        );
    }
}
