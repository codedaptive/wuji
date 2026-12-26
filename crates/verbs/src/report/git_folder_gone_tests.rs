// codechi:test zut

use std::path::Path;
use wuji_types::{GitError, Oid, SnapshotError, WujiTrailerError};
use crate::join::snapshot_failure;
use super::{git_folder_gone, snapshot_step_failure, ExitCode, Holder, OutValue, Report};

#[test]
fn only_a_no_folder_answer_for_the_own_folder_is_folder_gone() {
    let rows = [
        ("own", GitError::no_folder(Path::new("/w/cli")), vec![], Some(vec!["no folder at /w/cli; nothing changed"])),
        ("own after move", GitError::no_folder(Path::new("/w/cli")), vec!["a ref moved".to_string()], Some(vec!["a ref moved", "no folder at /w/cli; nothing else changed"])),
        ("other", GitError::no_folder(Path::new("/w/other")), vec![], None),
        ("ordinary", GitError::refusal(vec![], "git failed"), vec![], None),
    ];
    for (case, error, earlier, expected) in rows {
        let answer = git_folder_gone("save", &error, Path::new("/w/cli"), earlier);
        assert_eq!(answer, expected.map(|lines| Report {
            verb: "save".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
            lines: lines.into_iter().map(str::to_string).collect(), owner: Some("whoever gave the folder".to_string()),
            next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".to_string(),
            fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
        }), "{case}");
    }
}

#[test]
fn snapshot_failure_distinguishes_the_own_folder() {
    let rows = [
        ("own", "/w/cli", ExitCode::Refused, "folder-gone", "no folder at /w/cli; nothing changed", Some("whoever gave the folder"), "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand", vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))]),
        ("other", "/w/other", ExitCode::Failure, "failed", "a git run failed: git: no exit code: no folder at /w/other", None, "repeat the same command", vec![]),
    ];
    for (case, folder, exit, outcome, line, owner, next, fields) in rows {
        let error = SnapshotError::Git(GitError::no_folder(Path::new(folder)));
        assert_eq!(snapshot_failure("undo", error, Holder::Request, Some(Path::new("/w/cli"))), Report {
            verb: "undo".to_string(), exit, outcome: outcome.to_string(), lines: vec![line.to_string()],
            owner: owner.map(str::to_string), next: next.to_string(), fields,
        }, "{case}");
    }
    let rows = [
        ("trailers", SnapshotError::Trailers(WujiTrailerError::Git(GitError::no_folder(Path::new("/w/cli")))), vec!["no folder at /w/cli; nothing changed"]),
        ("index", SnapshotError::IndexNotSet { commit: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(), error: GitError::no_folder(Path::new("/w/cli")) }, vec!["the branch stands at commit 0123456789abcdef0123456789abcdef01234567; the snapshot ref may have moved", "no folder at /w/cli; nothing else changed"]),
    ];
    for (case, error, lines) in rows {
        assert_eq!(snapshot_failure("undo", error, Holder::Request, Some(Path::new("/w/cli"))), Report {
            verb: "undo".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
            lines: lines.into_iter().map(str::to_string).collect(), owner: Some("whoever gave the folder".to_string()),
            next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".to_string(),
            fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
        }, "{case}");
    }
}

#[test]
fn snapshot_step_failure_distinguishes_folder_and_earlier_move() {
    let rows = [
        ("own after move", "/w/cli", Some("a ref moved"), ExitCode::Refused, "folder-gone", vec!["a ref moved", "no folder at /w/cli; nothing else changed"], Some("whoever gave the folder"), "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand", vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))]),
        ("own", "/w/cli", None, ExitCode::Refused, "folder-gone", vec!["no folder at /w/cli; nothing changed"], Some("whoever gave the folder"), "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand", vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))]),
        ("other", "/w/other", None, ExitCode::Failure, "failed", vec!["git: no exit code: no folder at /w/other", "the branch did not move; the snapshot ref may have moved", "a repeat finishes the join once the failure above is fixed"], None, "repeat the same command", vec![]),
    ];
    for (case, folder, moved, exit, outcome, lines, owner, next, fields) in rows {
        let error = SnapshotError::Git(GitError::no_folder(Path::new(folder)));
        assert_eq!(snapshot_step_failure("join", &error, moved, Holder::Request, Some(Path::new("/w/cli"))), Report {
            verb: "join".to_string(), exit, outcome: outcome.to_string(), lines: lines.into_iter().map(str::to_string).collect(),
            owner: owner.map(str::to_string), next: next.to_string(), fields,
        }, "{case}");
    }
    let rows = [
        ("trailers after move", SnapshotError::Trailers(WujiTrailerError::Git(GitError::no_folder(Path::new("/w/cli")))), vec!["a ref moved", "no folder at /w/cli; nothing else changed"]),
        ("index after move", SnapshotError::IndexNotSet { commit: Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap(), error: GitError::no_folder(Path::new("/w/cli")) }, vec!["a ref moved", "the branch stands at commit 0123456789abcdef0123456789abcdef01234567; the snapshot ref may have moved", "no folder at /w/cli; nothing else changed"]),
    ];
    for (case, error, lines) in rows {
        assert_eq!(snapshot_step_failure("join", &error, Some("a ref moved"), Holder::Request, Some(Path::new("/w/cli"))), Report {
            verb: "join".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
            lines: lines.into_iter().map(str::to_string).collect(),
            owner: Some("whoever gave the folder".to_string()),
            next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".to_string(),
            fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
        }, "{case}");
    }
}
