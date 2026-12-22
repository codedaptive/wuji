// codechi:test rit
use folders::{FolderError, SetAsideLeft};
use oplog::LockError;
use super::folders_refused_report;
use crate::report::ExitCode;

#[test]
fn folders_refused_report_cases() {
    let rows = [
        (FolderError::FolderUnreachable { path: "/volume/r".into(), why: "volume missing".into() }, vec![], ExitCode::Refused, "refused", vec!["/volume/r cannot be reached: volume missing", "removed the guard's 2 hooks; nothing else changed"], "make /volume/r reachable again (mount its volume), then ccwuji uninit again"),
        (FolderError::Lock(LockError::BadName("x/y".into())), vec![SetAsideLeft { path: "/aside".into(), why: "denied".into() }], ExitCode::Failure, "failed", vec!["the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran", "left files set aside at /aside: denied; delete it yourself", "removed the guard's 2 hooks; the branches, refs and state are kept"], "report this line; nothing changed"),
        (FolderError::StepRefused { why: "blocked".into() }, vec![SetAsideLeft { path: "/aside".into(), why: "denied".into() }], ExitCode::Failure, "failed", vec!["a folder was not removed: refused by its step: blocked", "left files set aside at /aside: denied; delete it yourself", "removed the guard's 2 hooks; the branches, refs and state are kept"], "fix what it names, then ccwuji uninit again"),
    ];
    for (error, left, exit, outcome, lines, next) in rows {
        let report = folders_refused_report(&error, 2, &left);
        assert_eq!(report.exit, exit, "{error:?}");
        assert_eq!(report.outcome, outcome);
        assert_eq!(report.lines, lines);
        assert_eq!(report.next, next);
    }
}
