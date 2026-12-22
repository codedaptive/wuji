// codechi:test rit
//! restore_move_refused: a NotAFolder on a restored folder is the own folder's (its why, owner this request and the
//! new-request-folder next); files in the way and a branch at neither tip are owned by this request's folder; any
//! other move error has no owner; every error but NotAFolder has the repeat next.

use std::path::{Path, PathBuf};

use folders::FolderError;
use gitio::Oid;

use super::restore_move_refused;
use crate::report::{ExitCode, Report};

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).expect("a valid oid")
}

#[test]
fn restore_move_refused_words_each_move_error_with_its_owner() {
    let rows = [
        (
            FolderError::NotAFolder {
                path: PathBuf::from("/w/b"),
                reason: "the worktree has no Wuji record".to_string(),
            },
            "the folder /w/b on refs/heads/req/core/b could not move: /w/b is not a Wuji folder: the worktree has no \
             Wuji record",
            Some("this request"),
            "ask the zone coordinator for a new request folder",
        ),
        (
            FolderError::MoveRefused { path: PathBuf::from("/w/b"), paths: vec![PathBuf::from("src/a.rs")] },
            "the folder /w/b on refs/heads/req/core/b could not move: /w/b was not moved: local changes are in the way \
             at src/a.rs; nothing changed",
            Some("this request's folder"),
            "clear what stops the folder's move, then repeat the same ccwuji restore command; the repeat finishes the \
             move",
        ),
        (
            FolderError::BranchElsewhere {
                branch: "req/core/b".to_string(),
                at: Some(oid('c')),
                old: oid('a'),
                new: oid('b'),
            },
            "the folder /w/b on refs/heads/req/core/b could not move: branch req/core/b is at \
             cccccccccccccccccccccccccccccccccccccccc, neither the move's old tip aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa \
             nor its new tip bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            Some("this request's folder"),
            "clear what stops the folder's move, then repeat the same ccwuji restore command; the repeat finishes the \
             move",
        ),
        (
            FolderError::RemovedMeanwhile { folder: PathBuf::from("/w/b") },
            "the folder /w/b on refs/heads/req/core/b could not move: /w/b: the folder was removed before this run's checkout; nothing changed",
            None,
            "nothing to do: the folder is gone; ccwuji disk lists the folders that stand",
        ),
        (
            FolderError::BranchCheckedOut { branch: "req/core/b".to_string(), path: PathBuf::from("/w/c") },
            "the folder /w/b on refs/heads/req/core/b could not move: branch req/core/b is checked out in the folder at \
             /w/c",
            None,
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
                owner: owner.map(str::to_string),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{error:?}"
        );
    }
}
