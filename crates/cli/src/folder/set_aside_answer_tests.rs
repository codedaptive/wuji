//! set_aside_answer by its branches: released, finish deletes the folders and what it left is added (next ccwuji
//! sweep); release failed with folders set aside, finish is not called and each folder is added with the why "the
//! lock was not released, so nothing was deleted" after the lock report's line, keeping its exit and outcome, its next
//! then ccwuji sweep, for each verb's as_list (a list for keep and drop, an object for remove and remove --drop);
//! release failed or act refused with none set aside, the report unchanged and finish not called. The lock reports
//! are lock_report's for release_lock's errors (NotOurs, Io).

use std::cell::RefCell;
use std::path::PathBuf;

use folders::{SetAside, SetAsideLeft};
use oplog::LockError;

use super::set_aside_answer;
use crate::lock::lock_report;
use crate::report::{ExitCode, OutValue, Report};

const TRY_1: &str = "/w/.try-1.wuji-set-aside.1";
const TRY_2: &str = "/w/.try-2.wuji-set-aside.2";
const REQ: &str = "/w/.req.wuji-set-aside.3";
const LOCK: &str = "/r/.git/wuji/locks/join-a.lock";
const NOT_OURS_LINE: &str =
    "/r/.git/wuji/locks/join-a.lock is not ours to release: no lock file, so nothing to release";
const IO_LINE: &str =
    "/r/.git/wuji/locks/join-a.lock: permission denied; check that path's folder and its permissions, then run again";
const UNRELEASED: &str = "the lock was not released, so nothing was deleted";

fn report(exit: ExitCode, outcome: &str, lines: &[&str], next: &str, fields: Vec<(String, OutValue)>) -> Report {
    Report {
        verb: "folder".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: None,
        next: next.to_string(),
        fields,
    }
}

fn object(path: &str, why: &str) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(path.to_string())),
        ("why".to_string(), OutValue::Text(why.to_string())),
    ])
}

fn left_field(value: OutValue) -> Vec<(String, OutValue)> {
    vec![("set_aside_left".to_string(), value)]
}

fn not_ours() -> Report {
    lock_report("folder", &LockError::NotOurs { path: PathBuf::from(LOCK), holder: None })
}

fn io() -> Report {
    let source = std::io::Error::other("permission denied");
    lock_report("folder", &LockError::Io { path: PathBuf::from(LOCK), source, removed_guards: Vec::new() })
}

/// name, locked_act's answer, the set-aside paths, as_list, the answer, and the paths finish is called with (None:
/// not called).
type Row<'a> = (&'a str, Result<Report, Report>, Vec<&'a str>, bool, Report, Option<Vec<&'a str>>);

#[test]
fn the_answer_after_the_lock_by_branch() {
    let removed = || report(ExitCode::Done, "removed", &["removed it"], "nothing more for this request", Vec::new());
    let busy_line = "its files set aside at /w/.try-1.wuji-set-aside.1 were not all deleted: busy";
    let line = |path: &str| format!("its files set aside at {path} were not all deleted: {UNRELEASED}");
    let (try_1, try_2, req) = (line(TRY_1), line(TRY_2), line(REQ));
    let then_sweep = "repeat the same command, then ccwuji sweep";
    let failed = |lines: &[&str], next: &str, fields| report(ExitCode::Failure, "failed", lines, next, fields);
    let mut refused = report(ExitCode::Refused, "refused", &["the attempt is not saved"], "ccwuji save", Vec::new());
    refused.owner = Some("this request's folder".to_string());
    let rows: Vec<Row> = vec![
        (
            "released, keep",
            Ok(removed()),
            vec![TRY_1, TRY_2],
            true,
            report(
                ExitCode::Done,
                "removed",
                &["removed it", busy_line],
                "ccwuji sweep",
                left_field(OutValue::List(vec![object(TRY_1, "busy")])),
            ),
            Some(vec![TRY_1, TRY_2]),
        ),
        (
            "released, remove",
            Ok(removed()),
            vec![REQ],
            false,
            report(
                ExitCode::Done,
                "removed",
                &["removed it", busy_line],
                "ccwuji sweep",
                left_field(object(TRY_1, "busy")),
            ),
            Some(vec![REQ]),
        ),
        (
            "release failed, keep",
            Err(not_ours()),
            vec![TRY_1, TRY_2],
            true,
            failed(
                &[NOT_OURS_LINE, &try_1, &try_2],
                then_sweep,
                left_field(OutValue::List(vec![object(TRY_1, UNRELEASED), object(TRY_2, UNRELEASED)])),
            ),
            None,
        ),
        (
            "release failed, drop",
            Err(io()),
            vec![TRY_1],
            true,
            failed(&[IO_LINE, &try_1], then_sweep, left_field(OutValue::List(vec![object(TRY_1, UNRELEASED)]))),
            None,
        ),
        (
            "release failed, remove",
            Err(not_ours()),
            vec![REQ],
            false,
            failed(&[NOT_OURS_LINE, &req], then_sweep, left_field(object(REQ, UNRELEASED))),
            None,
        ),
        (
            "release failed, remove --drop",
            Err(not_ours()),
            vec![REQ],
            false,
            failed(&[NOT_OURS_LINE, &req], then_sweep, left_field(object(REQ, UNRELEASED))),
            None,
        ),
        (
            "release failed, none set aside",
            Err(not_ours()),
            vec![],
            true,
            failed(&[NOT_OURS_LINE], "repeat the same command", Vec::new()),
            None,
        ),
        ("act refused", Err(refused.clone()), vec![], false, refused, None),
    ];
    for (name, done, paths, as_list, expected, finished) in rows {
        let folders: Vec<SetAside> = paths
            .iter()
            .map(|path| SetAside { path: PathBuf::from(path), file: PathBuf::from("/r/.git/wuji/set-aside/x") })
            .collect();
        let called = RefCell::new(None);
        let finish = |set_aside: &[SetAside]| {
            *called.borrow_mut() = Some(set_aside.iter().map(|folder| folder.path.clone()).collect::<Vec<_>>());
            vec![SetAsideLeft { path: PathBuf::from(TRY_1), why: "busy".to_string() }]
        };
        assert_eq!(set_aside_answer(done, &folders, as_list, finish), expected, "{name}");
        let finished = finished.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>());
        assert_eq!(called.into_inner(), finished, "{name}");
    }
}
