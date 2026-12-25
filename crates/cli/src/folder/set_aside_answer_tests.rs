// codechi:test rit
//! set_aside_answer by its branches: released, finish deletes the folders and what it left is added (next ccwuji
//! sweep); release failed after a done act, finish is not called and the act's lines and fields come before the lock
//! report's, which keeps its exit, outcome and owner, then each folder with the why "the lock was not released, so
//! nothing was deleted", its next then ccwuji sweep, for each verb's as_list (a list for keep and drop, an object for
//! remove and remove --drop); release failed after keep's refused move, keep's report with the folders and no lock
//! line; release failed after a done act with none set aside, the joined report with set_aside_left an empty list or
//! null by as_list; lock not taken or act refused, the report unchanged and finish not called. The lock reports are
//! lock_report's for release_lock's errors (NotOurs, Io) and acquire's (Contended).

use std::cell::RefCell;
use std::path::PathBuf;

use folders::{SetAside, SetAsideLeft};
use wuji_types::LockError;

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

fn not_ours() -> Report {
    lock_report("folder", &LockError::NotOurs { path: PathBuf::from(LOCK), holder: None })
}

fn io() -> Report {
    let source = std::io::Error::other("permission denied");
    lock_report("folder", &LockError::Io { path: PathBuf::from(LOCK), source, removed_guards: Vec::new() })
}

fn contended() -> Report {
    lock_report("folder", &LockError::Contended { path: PathBuf::from(LOCK), removed_guards: Vec::new() })
}

/// name, locked_act's answer, the act's report, the set-aside paths, as_list, the answer, and the paths finish is
/// called with (None: not called).
type Row<'a> = (&'a str, Result<Report, Report>, Option<Report>, Vec<&'a str>, bool, Report, Option<Vec<&'a str>>);

#[test]
fn the_answer_after_the_lock_by_branch() {
    let act_field = || ("presence".to_string(), OutValue::Text("present".to_string()));
    let removed =
        || report(ExitCode::Done, "removed", &["removed it"], "nothing more for this request", vec![act_field()]);
    let busy_line = "its files set aside at /w/.try-1.wuji-set-aside.1 were not all deleted: busy";
    let line = |path: &str| format!("its files set aside at {path} were not all deleted: {UNRELEASED}");
    let (try_1, try_2, req) = (line(TRY_1), line(TRY_2), line(REQ));
    let then_sweep = "repeat the same command, then ccwuji sweep";
    let with_left = |value| vec![act_field(), ("set_aside_left".to_string(), value)];
    let failed = |lines: &[&str], next: &str, fields| report(ExitCode::Failure, "failed", lines, next, fields);
    let unreleased = |paths: &[&str]| OutValue::List(paths.iter().map(|path| object(path, UNRELEASED)).collect());
    let mut kept = report(
        ExitCode::Refused,
        "refused",
        &["kept attempt 2", "the request folder could not move"],
        "move those files out of the way, then ccwuji folder keep 2",
        vec![act_field()],
    );
    kept.owner = Some("this request's folder".to_string());
    let mut kept_left = report(
        ExitCode::Refused,
        "refused",
        &["kept attempt 2", "the request folder could not move", &try_1, &try_2],
        "move those files out of the way, then ccwuji folder keep 2, then ccwuji sweep",
        with_left(unreleased(&[TRY_1, TRY_2])),
    );
    kept_left.owner = Some("this request's folder".to_string());
    let mut refused = report(ExitCode::Refused, "refused", &["the attempt is not saved"], "ccwuji save", Vec::new());
    refused.owner = Some("this request's folder".to_string());
    let busy = report(
        ExitCode::Busy,
        "busy",
        &["the lock /r/.git/wuji/locks/join-a.lock kept changing hands; nothing ran"],
        "repeat the same command later",
        Vec::new(),
    );
    let rows: Vec<Row> = vec![
        (
            "released, keep",
            Ok(removed()),
            Some(removed()),
            vec![TRY_1, TRY_2],
            true,
            report(
                ExitCode::Done,
                "removed",
                &["removed it", busy_line],
                "ccwuji sweep",
                with_left(OutValue::List(vec![object(TRY_1, "busy")])),
            ),
            Some(vec![TRY_1, TRY_2]),
        ),
        (
            "released, remove",
            Ok(removed()),
            Some(removed()),
            vec![REQ],
            false,
            report(
                ExitCode::Done,
                "removed",
                &["removed it", busy_line],
                "ccwuji sweep",
                with_left(object(TRY_1, "busy")),
            ),
            Some(vec![REQ]),
        ),
        (
            "release failed after done, keep",
            Err(not_ours()),
            Some(removed()),
            vec![TRY_1, TRY_2],
            true,
            failed(&["removed it", NOT_OURS_LINE, &try_1, &try_2], then_sweep, with_left(unreleased(&[TRY_1, TRY_2]))),
            None,
        ),
        (
            "release failed after done, drop",
            Err(io()),
            Some(removed()),
            vec![TRY_1],
            true,
            failed(&["removed it", IO_LINE, &try_1], then_sweep, with_left(unreleased(&[TRY_1]))),
            None,
        ),
        (
            "release failed after done, remove",
            Err(not_ours()),
            Some(removed()),
            vec![REQ],
            false,
            failed(&["removed it", NOT_OURS_LINE, &req], then_sweep, with_left(object(REQ, UNRELEASED))),
            None,
        ),
        (
            "release failed after done, remove --drop",
            Err(io()),
            Some(removed()),
            vec![REQ],
            false,
            failed(&["removed it", IO_LINE, &req], then_sweep, with_left(object(REQ, UNRELEASED))),
            None,
        ),
        ("release failed after keep's move", Err(not_ours()), Some(kept), vec![TRY_1, TRY_2], true, kept_left, None),
        (
            "release failed after done, none set aside, list",
            Err(not_ours()),
            Some(removed()),
            vec![],
            true,
            failed(&["removed it", NOT_OURS_LINE], "repeat the same command", with_left(OutValue::List(Vec::new()))),
            None,
        ),
        (
            "release failed after done, none set aside, object",
            Err(not_ours()),
            Some(removed()),
            vec![],
            false,
            failed(&["removed it", NOT_OURS_LINE], "repeat the same command", with_left(OutValue::Null)),
            None,
        ),
        ("lock not taken", Err(contended()), None, vec![], true, busy, None),
        ("act refused", Err(refused.clone()), None, vec![], false, refused, None),
    ];
    for (name, done, acted, paths, as_list, expected, finished) in rows {
        let folders: Vec<SetAside> = paths
            .iter()
            .map(|path| SetAside { path: PathBuf::from(path), file: PathBuf::from("/r/.git/wuji/set-aside/x") })
            .collect();
        let called = RefCell::new(None);
        let finish = |set_aside: &[SetAside]| {
            *called.borrow_mut() = Some(set_aside.iter().map(|folder| folder.path.clone()).collect::<Vec<_>>());
            vec![SetAsideLeft { path: PathBuf::from(TRY_1), why: "busy".to_string() }]
        };
        assert_eq!(set_aside_answer(done, acted, &folders, as_list, finish), expected, "{name}");
        let finished = finished.map(|paths| paths.iter().map(PathBuf::from).collect::<Vec<_>>());
        assert_eq!(called.into_inner(), finished, "{name}");
    }
}
