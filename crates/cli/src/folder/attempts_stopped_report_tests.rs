// codechi:test zut
use std::path::Path;

use wuji_types::{AttemptsStopped, FolderError, GitError, LockError, LockRecord, RecordError};

use super::attempts_stopped_report;
use verbs::report::{ExitCode, OutValue, Report};

#[test]
fn attempts_stopped_report_names_failed_checkouts_before_the_refusal_and_reports_lock_faults() {
    let bad_name = || FolderError::Lock(LockError::BadName("x/y".into()));
    let held = || FolderError::Lock(LockError::Held {
        path: "/work/folder.lock".into(),
        holder: LockRecord { start: None, pid: 17, host: "host".into(), key: "op1".into(), since: 42 },
        removed_guards: vec![],
    });
    let removed = |folder: &str| FolderError::RemovedMeanwhile { folder: folder.into() };
    let io = || FolderError::Io {
        path: "/work/tries/try-1".into(),
        source: std::io::Error::other("checkout unavailable"),
    };
    let record = || FolderError::Record {
        path: "/work/tries/try-2".into(),
        error: RecordError { reason: "invalid record".into() },
    };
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
            ExitCode::Refused, "folder-gone", None, gone, vec![("folder".into(), OutValue::Text("/work/tries/try-3".into())), ("made".into(), OutValue::Number(2))],
        ),
        (
            "no refusal, one failed checkout",
            AttemptsStopped { refusal: None, checkouts: vec![(2, removed("/work/tries/try-2"))], made: 3 },
            vec![
                three,
                "the attempt folder /work/tries/try-2 was made, but its checkout failed: /work/tries/try-2: the folder was removed before this run's checkout; nothing changed",
            ],
            ExitCode::Refused, "folder-gone", None, gone, vec![("folder".into(), OutValue::Text("/work/tries/try-2".into())), ("made".into(), OutValue::Number(3))],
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
            "no refusal, held lock checkout",
            AttemptsStopped {
                refusal: None,
                checkouts: vec![(1, held())],
                made: 1,
            },
            vec![
                one,
                "the attempt folder /work/tries/try-1 was made, but its checkout failed: folders lock: /work/folder.lock is held by pid 17 on host host for op op1 since 42 (unix seconds); wait for it to finish",
            ],
            ExitCode::Busy, "busy", Some("pid 17 on host"), "repeat the same command later",
            vec![
                ("holder_pid".into(), OutValue::Number(17)),
                ("holder_host".into(), OutValue::Text("host".into())),
                ("holder_key".into(), OutValue::Text("op1".into())),
                ("since".into(), OutValue::Number(42)),
                ("made".into(), OutValue::Number(1)),
            ],
        ),
        (
            "no refusal, held lock before a bad name checkout",
            AttemptsStopped { refusal: None, checkouts: vec![(1, held()), (3, bad_name())], made: 3 },
            vec![
                three,
                "the attempt folder /work/tries/try-1 was made, but its checkout failed: folders lock: /work/folder.lock is held by pid 17 on host host for op op1 since 42 (unix seconds); wait for it to finish",
                "the attempt folder /work/tries/try-3 was made, but its checkout failed: the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault",
            ],
            ExitCode::Failure, "failed", None, "report this line", vec![("made".into(), OutValue::Number(3))],
        ),
        (
            "held lock refusal after a clean made folder",
            AttemptsStopped { refusal: Some(held()), checkouts: vec![], made: 1 },
            vec![
                one,
                "the lock /work/folder.lock is held by pid 17 on host for op op1 since 42 (unix seconds)",
            ],
            ExitCode::Busy, "busy", Some("pid 17 on host"), "repeat the same command later",
            vec![
                ("holder_pid".into(), OutValue::Number(17)),
                ("holder_host".into(), OutValue::Text("host".into())),
                ("holder_key".into(), OutValue::Text("op1".into())),
                ("since".into(), OutValue::Number(42)),
                ("made".into(), OutValue::Number(1)),
            ],
        ),
        (
            "held lock refusal before a bad name checkout",
            AttemptsStopped { refusal: Some(held()), checkouts: vec![(1, bad_name())], made: 1 },
            vec![
                one,
                "the attempt folder /work/tries/try-1 was made, but its checkout failed: the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault",
                "the lock /work/folder.lock is held by pid 17 on host for op op1 since 42 (unix seconds)",
            ],
            ExitCode::Failure, "failed", None, "report this line", vec![("made".into(), OutValue::Number(1))],
        ),
        (
            "bad name refusal over a held lock checkout",
            AttemptsStopped { refusal: Some(bad_name()), checkouts: vec![(1, held())], made: 1 },
            vec![
                one,
                "the attempt folder /work/tries/try-1 was made, but its checkout failed: folders lock: /work/folder.lock is held by pid 17 on host host for op op1 since 42 (unix seconds); wait for it to finish",
                fault,
            ],
            ExitCode::Failure, "failed", None, "report this line", vec![("made".into(), OutValue::Number(1))],
        ),
        (
            "no refusal, io checkout",
            AttemptsStopped { refusal: None, checkouts: vec![(1, io())], made: 1 },
            vec![one, "the attempt folder /work/tries/try-1 was made, but its checkout failed: /work/tries/try-1: checkout unavailable"],
            ExitCode::Failure, "failed", None, "repeat the same command",
            vec![("made".into(), OutValue::Number(1))],
        ),
        (
            "no refusal, git checkout",
            AttemptsStopped {
                refusal: None,
                checkouts: vec![(1, FolderError::Git(GitError {
                    args: vec!["checkout".into()], code: Some(1), stderr: "checkout failed".into(),
                }))],
                made: 1,
            },
            vec![one, "the attempt folder /work/tries/try-1 was made, but its checkout failed: git checkout: exit code 1: checkout failed"],
            ExitCode::Failure, "failed", None, "repeat the same command",
            vec![("made".into(), OutValue::Number(1))],
        ),
        (
            "no refusal, step refused checkout",
            AttemptsStopped {
                refusal: None,
                checkouts: vec![(1, FolderError::StepRefused { why: "path in the way".into() })],
                made: 1,
            },
            vec![one, "the attempt folder /work/tries/try-1 was made, but its checkout failed: refused by its step: path in the way"],
            ExitCode::Failure, "failed", None, "move what the step names out of the way, then repeat the same command",
            vec![("made".into(), OutValue::Number(1))],
        ),
        (
            "no refusal, record checkout",
            AttemptsStopped { refusal: None, checkouts: vec![(2, record())], made: 2 },
            vec![two, "the attempt folder /work/tries/try-2 was made, but its checkout failed: /work/tries/try-2: the folder record is not one Wuji writes: invalid record"],
            ExitCode::Refused, "refused", None,
            "make the folder again at another path with ccwuji folder zone <zone> <path> --actor <name> or ccwuji folder request <zone> <request> <path> --paths <path>... --actor <name>",
            vec![("made".into(), OutValue::Number(2))],
        ),
        (
            "no refusal, io before record checkout",
            AttemptsStopped { refusal: None, checkouts: vec![(1, io()), (2, record())], made: 2 },
            vec![
                two,
                "the attempt folder /work/tries/try-1 was made, but its checkout failed: /work/tries/try-1: checkout unavailable",
                "the attempt folder /work/tries/try-2 was made, but its checkout failed: /work/tries/try-2: the folder record is not one Wuji writes: invalid record",
            ],
            ExitCode::Failure, "failed", None, "repeat the same command",
            vec![("made".into(), OutValue::Number(2))],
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
    let mut failures = Vec::new();
    for (name, stopped, lines, exit, outcome, owner, next, fields) in rows {
        let actual = attempts_stopped_report(Path::new("/work/tries"), 3, &stopped);
        let expected = Report {
            verb: "folder".into(),
            exit,
            outcome: outcome.into(),
            lines: lines.into_iter().map(str::to_string).collect(),
            owner: owner.map(str::to_string),
            next: next.into(),
            fields,
        };
        if actual != expected {
            failures.push(format!("row {name}: actual {actual:#?}, expected {expected:#?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
