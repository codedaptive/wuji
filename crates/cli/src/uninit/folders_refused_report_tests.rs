// codechi:test zut
use folders::{FolderError, SetAsideLeft};
use wuji_types::LockError;
use super::folders_refused_report;
use crate::report::ExitCode;

#[test]
fn folders_refused_report_cases() {
    let left = [SetAsideLeft { path: "/aside".into(), why: "denied".into() }];
    let rows = [
        (
            FolderError::FolderUnreachable { path: "/volume/r".into(), why: "volume missing".into() },
            Some(&[][..]), ExitCode::Refused, "refused",
            vec!["/volume/r cannot be reached: volume missing", "removed the guard's 2 hooks; nothing else changed"],
            "make /volume/r reachable again (mount its volume), then ccwuji uninit again",
        ),
        (
            FolderError::FolderUnreachable { path: "/volume/r".into(), why: "volume missing".into() },
            None, ExitCode::Refused, "refused",
            vec![
                "/volume/r cannot be reached: volume missing",
                "the set-aside folders were not swept: a git run failed",
                "removed the guard's 2 hooks; nothing else changed",
            ],
            "make /volume/r reachable again (mount its volume), then ccwuji uninit again",
        ),
        (
            FolderError::Lock(LockError::BadName("x/y".into())), Some(&left[..]), ExitCode::Failure, "failed",
            vec![
                "removed the guard's 2 hooks; nothing else changed",
                "the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran",
                "left files set aside at /aside: denied; delete it yourself",
            ],
            "report this line",
        ),
        (
            FolderError::Lock(LockError::BadName("x/y".into())), None, ExitCode::Failure, "failed",
            vec![
                "removed the guard's 2 hooks; nothing else changed",
                "the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran",
                "the set-aside folders were not swept: a git run failed",
            ],
            "report this line",
        ),
        (
            FolderError::StepRefused { why: "blocked".into() }, Some(&left[..]), ExitCode::Failure, "failed",
            vec![
                "a folder was not removed: refused by its step: blocked",
                "left files set aside at /aside: denied; delete it yourself",
                "removed the guard's 2 hooks; the branches, refs and state are kept",
            ],
            "fix what it names, then ccwuji uninit again",
        ),
        (
            FolderError::StepRefused { why: "blocked".into() }, None, ExitCode::Failure, "failed",
            vec![
                "a folder was not removed: refused by its step: blocked",
                "the set-aside folders were not swept: a git run failed",
                "removed the guard's 2 hooks; the branches, refs and state are kept",
            ],
            "fix what it names, then ccwuji uninit again",
        ),
    ];
    for (error, left, exit, outcome, lines, next) in rows {
        let report = folders_refused_report(&error, 2, left);
        assert_eq!(report.exit, exit, "{error:?}");
        assert_eq!(report.outcome, outcome);
        assert_eq!(report.lines, lines);
        assert_eq!(report.next, next);
    }
}
