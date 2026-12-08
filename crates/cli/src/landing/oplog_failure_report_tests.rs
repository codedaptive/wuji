//! oplog_failure_report: a git failure in the op log names git's args, exit code and first stderr line; any other
//! op log error is one line.

use gitio::GitError;
use oplog::OplogError;

use super::oplog_failure_report;
use crate::report::{ExitCode, Report};

fn git(code: Option<i32>, stderr: &str) -> OplogError {
    OplogError::Git(GitError {
        args: vec!["update-ref".to_string(), "--stdin".to_string()],
        code,
        stderr: stderr.to_string(),
    })
}

fn failed(lines: &[&str]) -> Report {
    Report {
        verb: "land".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn oplog_failure_report_names_a_git_failure_and_nothing_else() {
    let rows = [
        (
            "git with an exit code",
            git(Some(128), "fatal: cannot lock ref 'refs/heads/x'\nmore\n"),
            failed(&[
                "git failed inside the op log",
                "git update-ref --stdin exited 128: fatal: cannot lock ref 'refs/heads/x'",
            ]),
        ),
        (
            "git with no exit code",
            git(None, "  killed  \n"),
            failed(&[
                "git failed inside the op log",
                "git update-ref --stdin exited with no exit code: killed",
            ]),
        ),
        (
            "not a git failure",
            OplogError::Malformed { line: None, reason: "oplog text".to_string() },
            failed(&["the op log could not be read or written"]),
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(oplog_failure_report("land", &error), expected, "{name}");
    }
}
