use std::path::Path;

use folders::FolderError;
use wuji_types::GitError;

use super::disk_error_report;
use crate::report::{ExitCode, Report};
use crate::upkeep::folders_error_report;

#[test]
fn disk_names_the_failed_git_run_and_delegates_other_errors() {
    let cwd = Path::new("/w/main");
    for (args, stderr, line) in [
        (
            vec!["-C", "/w/fix-1", "status", "--porcelain"], "fatal: index file corrupt\nmore",
            "ccwuji disk: a git run failed: git status --porcelain in /w/fix-1: fatal: index file corrupt",
        ),
        (vec!["for-each-ref"], "fatal: x", "ccwuji disk: a git run failed: git for-each-ref in /w/main: fatal: x"),
        (vec![], "fatal: y", "ccwuji disk: a git run failed in /w/main: fatal: y"),
        (
            vec!["-C", "/w/fix-1"], "fatal: not a git repository",
            "ccwuji disk: a git run failed in /w/fix-1: fatal: not a git repository",
        ),
        (vec!["status"], "", "ccwuji disk: a git run failed: git status in /w/main"),
        (vec!["status"], "\n  \nfatal: z", "ccwuji disk: a git run failed: git status in /w/main: fatal: z"),
    ] {
        let error = FolderError::Git(GitError {
            args: args.into_iter().map(str::to_string).collect(),
            code: Some(128),
            stderr: stderr.into(),
        });
        assert_eq!(disk_error_report(&error, cwd), Report {
            verb: "disk".into(),
            exit: ExitCode::Failure,
            outcome: "failed".into(),
            lines: vec![line.into()],
            owner: None,
            next: "repeat the same command".into(),
            fields: vec![],
        });
    }
    let probe = FolderError::DiskProbe { path: cwd.into(), reason: "permission denied".into() };
    assert_eq!(disk_error_report(&probe, cwd), folders_error_report("disk", &probe));
}
