// codechi:test zut
use wuji_types::{FolderError, GitError, SetAsideLeft};

use super::uninit_set_aside_failure_report;
use verbs::report::ExitCode;

#[test]
fn partly_removed_follows_set_aside_and_guard_lines() {
    let report = uninit_set_aside_failure_report(
        &FolderError::PartlyRemoved { path: "/wt/a".into(), left: vec![".git".into(), "build".into()] },
        2, 3,
        &[SetAsideLeft { path: "/aside".into(), why: "denied".into() }],
        Some("core.hooksPath stays .githooks".into()),
    );
    assert_eq!(report.verb, "uninit");
    assert_eq!(report.exit, ExitCode::Failure);
    assert_eq!(report.outcome, "failed");
    assert_eq!(report.lines, [
        "the set-aside folders were not swept",
        "left files set aside at /aside: denied; delete it yourself",
        "removed the guard's 2 hooks and 3 folders; the branches, refs and state are kept",
        "core.hooksPath stays .githooks",
        "/wt/a was partly removed: git removed its worktree entry and left .git, build",
        "its saved work is in its branch, but files git ignores or the snapshot leaves out are in no commit, and some may be left there",
    ]);
    assert_eq!(report.owner.as_deref(), Some("whoever holds files in /wt/a open, or may delete them"));
    assert_eq!(report.next, "copy out of /wt/a any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep");
    assert!(report.fields.is_empty());
}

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
