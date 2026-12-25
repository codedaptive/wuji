// codechi:test zut
use folders::{FolderError, SetAsideLeft};
use wuji_types::GitError;

use super::uninit_set_aside_failure_report;
use crate::report::ExitCode;

#[test]
fn uninit_set_aside_failure_report_cases() {
    let error = FolderError::Git(GitError { args: vec!["rev-parse".to_string()], code: Some(128), stderr: "fatal".into() });
    for (hooks, folders, left, guard, lines) in [
        (
            0, 1, vec![], None,
            vec![
                "ccwuji uninit: a git run failed",
                "the set-aside folders were not swept",
                "removed the guard's 0 hooks and 1 folders; the branches, refs and state are kept",
            ],
        ),
        (
            2, 3,
            vec![SetAsideLeft { path: "/aside".into(), why: "denied".into() }],
            Some("core.hooksPath stays .githooks".into()),
            vec![
                "ccwuji uninit: a git run failed",
                "the set-aside folders were not swept",
                "left files set aside at /aside: denied; delete it yourself",
                "removed the guard's 2 hooks and 3 folders; the branches, refs and state are kept",
                "core.hooksPath stays .githooks",
            ],
        ),
    ] {
        let report = uninit_set_aside_failure_report(&error, hooks, folders, &left, guard);
        assert_eq!(report.exit, ExitCode::Failure, "{hooks} hooks");
        assert_eq!(report.outcome, "failed", "{hooks} hooks");
        assert_eq!(report.owner, None, "{hooks} hooks");
        assert_eq!(report.next, "fix what it names, then ccwuji uninit again", "{hooks} hooks");
        assert_eq!(report.lines, lines, "{hooks} hooks");
    }
}
