// codechi:test zut

use std::path::{Path, PathBuf};

use wuji_types::{FolderError, LockError, Oid};

use super::restore_move_refused;
use verbs::report::{ExitCode, OutValue, Report};

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).expect("a valid oid")
}

#[test]
fn restore_move_refused_words_each_move_error_with_its_owner() {
    let rows = [
        (
            FolderError::Lock(LockError::BadName("x/y".into())),
            ExitCode::Failure,
            "failed",
            vec![
                "the refs are restored as of op op-1",
                "moved the folder /w/a to its ref's restored value",
                "the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran",
            ],
            None,
            "report this line",
        ),
        (
            FolderError::RemovedMeanwhile { folder: PathBuf::from("/w/b") },
            ExitCode::Refused,
            "folder-gone",
            vec![
                "the refs are restored as of op op-1",
                "moved the folder /w/a to its ref's restored value",
                "/w/b: the folder was removed before this run's checkout; nothing changed",
            ],
            None,
            "nothing to do: the folder is gone; ccwuji disk lists the folders that stand",
        ),
        (
            FolderError::NotAFolder {
                path: PathBuf::from("/w/b"),
                reason: "the worktree has no Wuji record".to_string(),
            },
            ExitCode::Refused,
            "refused",
            vec![
                "the refs are restored as of op op-1",
                "moved the folder /w/a to its ref's restored value",
                "the folder /w/b on refs/heads/req/core/b could not move: /w/b is not a Wuji folder: the worktree has no \
                 Wuji record",
            ],
            Some("this request"),
            "ask the zone coordinator for a new request folder",
        ),
        (
            FolderError::MoveRefused { path: PathBuf::from("/w/b"), paths: vec![PathBuf::from("src/a.rs")] },
            ExitCode::Refused,
            "refused",
            vec![
                "the refs are restored as of op op-1",
                "moved the folder /w/a to its ref's restored value",
                "the folder /w/b on refs/heads/req/core/b could not move: /w/b was not moved: local changes are in the way \
                 at src/a.rs; nothing changed",
            ],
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
            ExitCode::Refused,
            "refused",
            vec![
                "the refs are restored as of op op-1",
                "moved the folder /w/a to its ref's restored value",
                "the folder /w/b on refs/heads/req/core/b could not move: branch req/core/b is at \
                 cccccccccccccccccccccccccccccccccccccccc, neither the move's old tip aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa \
                 nor its new tip bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            ],
            Some("this request's folder"),
            "clear what stops the folder's move, then repeat the same ccwuji restore command; the repeat finishes the \
             move",
        ),
        (
            FolderError::BranchCheckedOut { branch: "req/core/b".to_string(), path: PathBuf::from("/w/c") },
            ExitCode::Refused,
            "refused",
            vec![
                "the refs are restored as of op op-1",
                "moved the folder /w/a to its ref's restored value",
                "the folder /w/b on refs/heads/req/core/b could not move: branch req/core/b is checked out in the folder at \
                 /w/c",
            ],
            None,
            "clear what stops the folder's move, then repeat the same ccwuji restore command; the repeat finishes the \
             move",
        ),
    ];
    for (error, exit, outcome, lines, owner, next) in rows {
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
                exit,
                outcome: outcome.to_string(),
                lines: lines.into_iter().map(str::to_string).collect(),
                owner: owner.map(str::to_string),
                next: next.to_string(),
                fields: if outcome == "folder-gone" {
                    vec![("folder".into(), OutValue::Text("/w/b".into()))]
                } else {
                    Vec::new()
                },
            },
            "{error:?}"
        );
    }
}
