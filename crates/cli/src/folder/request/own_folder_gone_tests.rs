// codechi:test zut

use std::path::{Path, PathBuf};
use wuji_types::{FolderError, GitError, JoinError, JoinRunError, Oid, SnapshotError, WujiTrailerError, ZoneResolveError};
use crate::{absorb::absorb_join_refusal, join::join_refusal_report, need::need_error_report, resolve::{resolve_refusal_report, zone_resolve_error_report}, save::snapshot_error_report, status::saved_state_report, undo::restore_check_report};
use super::own_folder_gone;
use verbs::report::{ExitCode, Holder, OutValue, Report};

fn gone(verb: &str) -> Report {
    Report {
        verb: verb.to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
        lines: vec!["no folder at /w/cli; nothing changed".to_string()],
        owner: Some("whoever gave the folder".to_string()),
        next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".to_string(),
        fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
    }
}

#[test]
fn need_error_report_distinguishes_missing_folders() {
    let rows = [
        ("own", FolderError::Git(GitError::no_folder(Path::new("/w/cli"))), gone("need")),
        ("other", FolderError::Git(GitError::no_folder(Path::new("/w/other"))), Report {
            verb: "need".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
            lines: vec!["git: no exit code: no folder at /w/other".to_string()], owner: None,
            next: "repeat the same command".to_string(), fields: vec![],
        }),
        ("removed meanwhile", FolderError::RemovedMeanwhile { folder: PathBuf::from("/w/cli") }, Report {
            verb: "need".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
            lines: vec!["/w/cli: the folder was removed before this run's checkout; nothing changed".to_string()],
            owner: None, next: "nothing to do: the folder is gone; ccwuji disk lists the folders that stand".to_string(),
            fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
        }),
    ];
    for (case, error, expected) in rows {
        assert_eq!(need_error_report(&error, Path::new("/w/cli"), Holder::Request), expected, "{case}");
    }
}

#[test]
fn saved_state_report_distinguishes_missing_folders() {
    let rows = [
        ("own", "/w/cli", gone("status")),
        ("other", "/w/other", Report {
            verb: "status".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
            lines: vec!["git failed while building the folder's tree".to_string()], owner: None,
            next: "repeat the same command".to_string(), fields: vec![],
        }),
    ];
    for (case, folder, expected) in rows {
        let error = SnapshotError::Git(GitError::no_folder(Path::new(folder)));
        assert_eq!(saved_state_report(&error, "r1", "z1", "status", None, Some(Path::new("/w/cli"))), expected, "{case}");
    }
}

#[test]
fn snapshot_error_report_distinguishes_missing_folders() {
    let oid = Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
    let rows = [
        ("git own", SnapshotError::Git(GitError::no_folder(Path::new("/w/cli"))), gone("snapshot")),
        ("trailers own", SnapshotError::Trailers(WujiTrailerError::Git(GitError::no_folder(Path::new("/w/cli")))), gone("snapshot")),
        ("index own", SnapshotError::IndexNotSet { commit: oid, error: GitError::no_folder(Path::new("/w/cli")) }, Report {
            lines: vec![
                "the branch stands at commit 0123456789abcdef0123456789abcdef01234567; the snapshot ref may have moved".to_string(),
                "no folder at /w/cli; nothing else changed".to_string(),
            ],
            ..gone("snapshot")
        }),
    ];
    for (case, error, expected) in rows {
        assert_eq!(snapshot_error_report(&error, Holder::Request, Some(Path::new("/w/cli"))), expected, "{case}");
    }
    let rows = [
        ("other", Some(Path::new("/w/cli")), "/w/other", "git: no exit code: no folder at /w/other"),
        ("no own", None, "/w/cli", "git: no exit code: no folder at /w/cli"),
    ];
    for (case, own, folder, line) in rows {
        let error = SnapshotError::Git(GitError::no_folder(Path::new(folder)));
        assert_eq!(snapshot_error_report(&error, Holder::Request, own), Report {
            verb: "snapshot".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
            lines: vec![line.to_string()], owner: None,
            next: "repeat the same command".to_string(), fields: vec![],
        }, "{case}");
    }
    let rows = [
        ("trailers other", SnapshotError::Trailers(WujiTrailerError::Git(GitError::no_folder(Path::new("/w/other")))), "HEAD's Wuji trailers could not be read: git: no exit code: no folder at /w/other"),
        ("index other", SnapshotError::IndexNotSet { commit: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(), error: GitError::no_folder(Path::new("/w/other")) }, "commit 0123456789abcdef0123456789abcdef01234567 was written but the folder's index was not set: git: no exit code: no folder at /w/other"),
    ];
    for (case, error, line) in rows {
        assert_eq!(snapshot_error_report(&error, Holder::Request, Some(Path::new("/w/cli"))), Report {
            verb: "snapshot".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
            lines: vec![line.to_string()], owner: None, next: "repeat the same command".to_string(), fields: vec![],
        }, "{case}");
    }
}

fn joined_errors() -> [( &'static str, JoinRunError); 2] {
    [
        ("git", JoinRunError::Git(GitError::no_folder(Path::new("/w/cli")))),
        ("replay git", JoinRunError::Replay(JoinError::Git(GitError::no_folder(Path::new("/w/cli"))))),
    ]
}

fn gone_after_move(verb: &str) -> Report {
    Report {
        lines: vec!["a ref moved".to_string(), "no folder at /w/cli; nothing else changed".to_string()],
        ..gone(verb)
    }
}

#[test]
fn join_refusal_report_distinguishes_missing_folders() {
    for (case, error) in joined_errors() {
        assert_eq!(join_refusal_report("join", &error, Some("a ref moved"), Holder::Request, Some(Path::new("/w/cli"))), gone_after_move("join"), "{case}");
    }
    let error = JoinRunError::Git(GitError::no_folder(Path::new("/w/other")));
    assert_eq!(join_refusal_report("join", &error, None, Holder::Request, Some(Path::new("/w/cli"))), Report {
        verb: "join".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
        lines: vec!["git: no exit code: no folder at /w/other".to_string()], owner: None,
        next: "repeat the same command".to_string(), fields: vec![],
    }, "other");
}

#[test]
fn resolve_refusal_report_distinguishes_missing_folders() {
    for (case, error) in joined_errors() {
        assert_eq!(resolve_refusal_report(&error, Some("a ref moved"), "ccwuji resolve", Holder::Request, Some(Path::new("/w/cli"))), gone_after_move("resolve"), "{case}");
    }
    let error = JoinRunError::Git(GitError::no_folder(Path::new("/w/other")));
    assert_eq!(resolve_refusal_report(&error, None, "ccwuji resolve", Holder::Request, Some(Path::new("/w/cli"))), Report {
        verb: "resolve".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
        lines: vec!["git: no exit code: no folder at /w/other".to_string()], owner: None,
        next: "repeat the same command".to_string(), fields: vec![],
    }, "other");
}

#[test]
fn absorb_join_refusal_distinguishes_missing_folders() {
    for holder in [Holder::Request, Holder::Checkout] {
        for (case, error) in joined_errors() {
            assert_eq!(absorb_join_refusal(&error, Some("a ref moved"), holder, Some(Path::new("/w/cli"))), gone_after_move("absorb"), "{case}");
        }
    }
    let error = JoinRunError::Git(GitError::no_folder(Path::new("/w/other")));
    assert_eq!(absorb_join_refusal(&error, None, Holder::Request, Some(Path::new("/w/cli"))), Report {
        verb: "absorb".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
        lines: vec!["git: no exit code: no folder at /w/other".to_string()], owner: None,
        next: "repeat the same command".to_string(), fields: vec![],
    }, "other");
}

#[test]
fn restore_check_report_distinguishes_missing_folders() {
    for (case, error) in joined_errors() {
        assert_eq!(restore_check_report(&error, Holder::Request, Some(Path::new("/w/cli"))), gone("undo"), "{case}");
    }
    let error = JoinRunError::Git(GitError::no_folder(Path::new("/w/other")));
    assert_eq!(restore_check_report(&error, Holder::Request, Some(Path::new("/w/cli"))), Report {
        verb: "undo".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
        lines: vec!["git failed: git: no exit code: no folder at /w/other".to_string(), "nothing was changed".to_string()],
        owner: None, next: "repeat the same command".to_string(), fields: vec![],
    }, "other");
}

#[test]
fn zone_resolve_error_report_distinguishes_missing_folders() {
    let rows = [
        ("git", ZoneResolveError::Git(GitError::no_folder(Path::new("/w/cli")))),
        ("join git", ZoneResolveError::Join(JoinError::Git(GitError::no_folder(Path::new("/w/cli"))))),
    ];
    for (case, error) in rows {
        assert_eq!(zone_resolve_error_report(error, "cli", &[], &[], Path::new("/w/state"), Some(Path::new("/w/cli"))), gone("resolve"), "{case}");
    }
    let error = ZoneResolveError::Git(GitError::no_folder(Path::new("/w/other")));
    assert_eq!(zone_resolve_error_report(error, "cli", &[], &[], Path::new("/w/state"), Some(Path::new("/w/cli"))), Report {
        verb: "resolve".to_string(), exit: ExitCode::Failure, outcome: "failed".to_string(),
        lines: vec!["git: no exit code: no folder at /w/other".to_string()],
        owner: Some("the zone's coordinator".to_string()), next: "repeat the same command".to_string(), fields: vec![],
    }, "other");
}

#[test]
fn only_the_verbs_own_missing_folder_is_folder_gone() {
    let rows = [
        ("own", FolderError::Git(GitError::no_folder(Path::new("/w/cli"))), vec![], Some(vec!["no folder at /w/cli; nothing changed"])),
        ("own after move", FolderError::Git(GitError::no_folder(Path::new("/w/cli"))), vec!["a ref moved".to_string()], Some(vec!["a ref moved", "no folder at /w/cli; nothing else changed"])),
        ("other", FolderError::Git(GitError::no_folder(Path::new("/w/other"))), vec![], None),
        ("ordinary git error", FolderError::Git(GitError::refusal(vec![], "git failed")), vec![], None),
        ("not git", FolderError::NotSaved { path: PathBuf::from("/w/cli") }, vec![], None),
    ];
    for (case, error, earlier, lines) in rows {
        assert_eq!(own_folder_gone("folder", &error, Path::new("/w/cli"), earlier), lines.map(|lines| Report {
            verb: "folder".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
            lines: lines.into_iter().map(str::to_string).collect(), owner: Some("whoever gave the folder".to_string()),
            next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".to_string(),
            fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
        }), "{case}");
    }
}
