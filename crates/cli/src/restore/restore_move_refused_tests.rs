//! restore_move_refused: a NotAFolder on a restored folder is the own folder's (its why, owner this request and the
//! new-request-folder next); any other move error keeps the restore report's owner and repeat next.

use std::path::{Path, PathBuf};

use folders::FolderError;

use super::restore_move_refused;
use crate::report::{ExitCode, Report};

#[test]
fn restore_move_refused_words_a_not_a_folder_as_the_own_folder() {
    let rows = [
        (
            FolderError::NotAFolder {
                path: PathBuf::from("/w/b"),
                reason: "the worktree has no Wuji record".to_string(),
            },
            "the folder /w/b on refs/heads/req/core/b could not move: /w/b is not a Wuji folder: the worktree has no \
             Wuji record",
            "this request",
            "ask the zone coordinator for a new request folder",
        ),
        (
            FolderError::MoveRefused { path: PathBuf::from("/w/b"), paths: vec![PathBuf::from("src/a.rs")] },
            "the folder /w/b on refs/heads/req/core/b could not move: /w/b was not moved: local changes are in the way \
             at src/a.rs; nothing changed",
            "the agent working in /w/b",
            "clear what stops the folder's move, then repeat the same ccwuji restore command; the repeat finishes the \
             move",
        ),
    ];
    for (error, line, owner, next) in rows {
        assert_eq!(
            restore_move_refused(
                "op-1",
                &[PathBuf::from("/w/a")],
                Path::new("/w/b"),
                "refs/heads/req/core/b",
                &error
            ),
            Report {
                verb: "restore".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    "the refs are restored as of op op-1".to_string(),
                    "moved the folder /w/a to its ref's restored value".to_string(),
                    line.to_string(),
                ],
                owner: Some(owner.to_string()),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{error:?}"
        );
    }
}
