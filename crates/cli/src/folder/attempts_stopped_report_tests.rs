// codechi:test zut
use std::path::Path;

use wuji_types::{AttemptsStopped, FolderError, LockError};

use super::attempts_stopped_report;
use verbs::report::{ExitCode, OutValue, Report};

#[test]
fn attempts_stopped_report_names_failed_checkouts_before_the_refusal_and_reports_lock_faults() {
    let bad_name = || FolderError::Lock(LockError::BadName("x/y".into()));
    let removed = |folder: &str| FolderError::RemovedMeanwhile { folder: folder.into() };
    let one = "made 1 of 3 attempt folders under /work/tries before the stop; they stand";
    let two = "made 2 of 3 attempt folders under /work/tries before the stop; they stand";
    let three = "made 3 of 3 attempt folders under /work/tries before the stop; they stand";
    let fault = "the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault";
    let first = "the attempt folder /work/tries/try-1 was made, but its checkout failed: /work/tries/try-1: the folder was removed before this run's checkout; nothing changed";
    let gone = "nothing to do: the folder is gone; ccwuji disk lists the folders that stand";
    let rows = [
        (
            "bad refusal after checkout",
            AttemptsStopped {
                refusal: Some(bad_name()),
                checkouts: vec![(1, removed("/work/tries/try-1"))],
                made: 1,
            },
            vec![one, first, fault],
            ExitCode::Failure, "failed", None,"report this line", vec![("made".into(), OutValue::Number(1))],
        ),
        (
            "bad refusal without checkouts",
            AttemptsStopped { refusal: Some(bad_name()), checkouts: vec![], made: 0 },
            vec!["the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran"],
            ExitCode::Failure, "failed", None,"report this line; nothing changed", vec![],
        ),
        (
            "no refusal, first checkout sets owner and next",
            AttemptsStopped {
                refusal: None,
                checkouts: vec![
                    (1, FolderError::ZoneBranchMissing { branch: "zone/core".into() }),
                    (2, FolderError::RequestBranchMissing { branch: "req/core/task".into() }),
                ],
                made: 2,
            },
            vec![
                two,
                "the attempt folder /work/tries/try-1 was made, but its checkout failed: zone branch zone/core does not exist",
                "the attempt folder /work/tries/try-2 was made, but its checkout failed: request branch req/core/task does not exist",
            ],
            ExitCode::Refused, "refused", Some("the zone's coordinator"),
            "ccwuji folder zone <zone> <path> --start <commit> --actor <name>, then repeat",
            vec![("made".into(), OutValue::Number(2))],
        ),
        (
            "checkout fault before missing request branch",
            AttemptsStopped {
                refusal: Some(FolderError::RequestBranchMissing { branch: "req/core/task".into() }),
                checkouts: vec![(2, bad_name())],
                made: 2,
            },
            vec![
                two,
                "the attempt folder /work/tries/try-2 was made, but its checkout failed: the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault",
                "request branch req/core/task does not exist",
            ],
            ExitCode::Failure, "failed", None,"report this line", vec![("made".into(), OutValue::Number(2))],
        ),
        (
            "bad refusal after clean made folders",
            AttemptsStopped { refusal: Some(bad_name()), checkouts: vec![], made: 2 },
            vec![two, fault],
            ExitCode::Failure, "failed", None,"report this line", vec![("made".into(), OutValue::Number(2))],
        ),
        (
            "removed meanwhile after clean made folders",
            AttemptsStopped { refusal: Some(removed("/work/tries/try-3")), checkouts: vec![], made: 2 },
            vec![two, "/work/tries/try-3: the folder was removed before this run's checkout"],
            ExitCode::Refused, "folder-gone", None, gone, vec![("made".into(), OutValue::Number(2))],
        ),
        (
            "no refusal, one failed checkout",
            AttemptsStopped { refusal: None, checkouts: vec![(2, removed("/work/tries/try-2"))], made: 3 },
            vec![
                three,
                "the attempt folder /work/tries/try-2 was made, but its checkout failed: /work/tries/try-2: the folder was removed before this run's checkout; nothing changed",
            ],
            ExitCode::Refused, "folder-gone", None, gone, vec![("made".into(), OutValue::Number(3))],
        ),
        (
            "no refusal, partly removed checkout",
            AttemptsStopped {
                refusal: None,
                checkouts: vec![(2, FolderError::PartlyRemoved {
                    path: "/work/tries/try-2".into(),
                    left: vec![".git".into(), "build".into()],
                })],
                made: 3,
            },
            vec![
                three,
                "the attempt folder /work/tries/try-2 was made, but its checkout failed: /work/tries/try-2 was partly removed: git removed its worktree entry and left .git, build; its saved work is in its branch, but files git ignores or the snapshot leaves out are in no commit, and some may be left there",
            ],
            ExitCode::Failure, "failed", Some("whoever holds files in /work/tries/try-2 open, or may delete them"),
            "copy out of /work/tries/try-2 any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep",
            vec![("made".into(), OutValue::Number(3))],
        ),
        (
            "no refusal, later checkout fault",
            AttemptsStopped {
                refusal: None,
                checkouts: vec![(1, removed("/work/tries/try-1")), (3, bad_name())],
                made: 3,
            },
            vec![
                three, first,
                "the attempt folder /work/tries/try-3 was made, but its checkout failed: the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault",
            ],
            ExitCode::Failure, "failed", None,"report this line", vec![("made".into(), OutValue::Number(3))],
        ),
    ];
    for (name, stopped, lines, exit, outcome, owner, next, fields) in rows {
        assert_eq!(
            attempts_stopped_report(Path::new("/work/tries"), 3, &stopped),
            Report {
                verb: "folder".into(),
                exit,
                outcome: outcome.into(),
                lines: lines.into_iter().map(str::to_string).collect(),
                owner: owner.map(str::to_string),
                next: next.into(),
                fields,
            },
            "row {name}"
        );
    }
}
