// codechi:test zut
use wuji_types::{FolderError, LockError, SetAsideLeft};
use super::folders_refused_report;
use verbs::report::ExitCode;

#[test]
fn partly_removed_reports_kept_state_and_set_aside_status() {
    let error = FolderError::PartlyRemoved { path: "/wt/a".into(), left: vec![".git".into(), "build".into()] };
    let rows: [(Option<&[SetAsideLeft]>, Vec<&str>); 2] = [
        (Some(&[]), vec![
            "removed the guard's 3 hooks; the branches, refs and state are kept",
            "/wt/a was partly removed: git removed its worktree entry and left .git, build",
            "its saved work is in its branch, but files git ignores or the snapshot leaves out are in no commit, and some may be left there",
        ]),
        (None, vec![
            "removed the guard's 3 hooks; the branches, refs and state are kept",
            "the set-aside folders were not swept: a git run failed",
            "/wt/a was partly removed: git removed its worktree entry and left .git, build",
            "its saved work is in its branch, but files git ignores or the snapshot leaves out are in no commit, and some may be left there",
        ]),
    ];
    for (left, lines) in rows {
        let report = folders_refused_report(&error, 3, left);
        assert_eq!(report.verb, "uninit");
        assert_eq!(report.exit, ExitCode::Failure);
        assert_eq!(report.outcome, "failed");
        assert_eq!(report.lines, lines, "left {left:?}");
        assert_eq!(report.owner.as_deref(), Some("whoever holds files in /wt/a open, or may delete them"));
        assert_eq!(report.next, "copy out of /wt/a any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep");
    }
}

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
