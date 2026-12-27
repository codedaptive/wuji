// codechi:test zut

use std::path::PathBuf;

use wuji_types::{FolderError, GitError, LockError, LockRecord, OplogError};

use super::sweep_build_failure_report;
use verbs::report::{ExitCode, OutValue, Report};

const FIRST: &str = "the refs listed were deleted; clearing the idle build dirs failed";

fn deleted() -> Vec<String> {
    vec!["refs/wuji/replayed/gone/abc".to_string(), "refs/t3/old".to_string()]
}

fn expected(why: &str) -> Report {
    Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![
            FIRST.to_string(),
            "deleted refs/wuji/replayed/gone/abc".to_string(),
            "deleted refs/t3/old".to_string(),
            why.to_string(),
        ],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: vec![(
            "deleted".to_string(),
            OutValue::Texts(vec!["refs/wuji/replayed/gone/abc".to_string(), "refs/t3/old".to_string()]),
        )],
    }
}

fn git_error() -> GitError {
    GitError { args: vec!["rev-parse".to_string()], code: Some(128), stderr: "fatal: gitio text 5521".to_string() }
}

#[test]
fn an_io_failure_lists_the_deleted_refs_then_folder_error_whys_line() {
    let error = FolderError::Io { path: PathBuf::from("/w/fix-1/target"), source: std::io::Error::other("disk gone") };
    assert_eq!(sweep_build_failure_report(&deleted(), &error), expected("/w/fix-1/target: disk gone"));
}

#[test]
fn a_zone_folder_is_owned_by_the_zones_coordinator() {
    let error = FolderError::ZoneFolder { path: PathBuf::from("/w/core"), zone: "core".to_string() };
    assert_eq!(sweep_build_failure_report(&deleted(), &error).owner.as_deref(), Some("the zone's coordinator"));
}

#[test]
fn a_checkout_not_on_its_parent_is_listed_after_deleted_refs() {
    let error = FolderError::NotOnParent {
        path: PathBuf::from("/w/fix"),
        branch: "refs/heads/feature/x".to_string(),
        parent: "refs/heads/topic/a".to_string(),
    };
    let report = sweep_build_failure_report(&deleted(), &error);
    assert!(report.lines.iter().any(|line| {
        line == "branch feature/x of /w/fix is not contained in topic/a, and its changes are not on it"
    }));
}

#[test]
fn checkout_errors_list_the_deleted_refs_then_folder_error_whys_line() {
    let rows = [
        (FolderError::ParentMissing { parent: "refs/heads/main".to_string() }, "main does not exist"),
        (
            FolderError::CheckoutFolder { path: PathBuf::from("/w/a") },
            "/w/a is a Wuji checkout, which has no zone, request or attempt",
        ),
    ];
    for (error, line) in rows {
        assert_eq!(sweep_build_failure_report(&deleted(), &error), expected(line), "{error:?}");
    }
}

#[test]
fn a_git_failure_is_in_the_clis_words_without_gitios_text() {
    let report = sweep_build_failure_report(&deleted(), &FolderError::Git(git_error()));
    assert_eq!(report, expected("a git run failed"));
    assert!(!format!("{report:?}").contains("5521"), "{report:?}");
}

#[test]
fn an_oplog_failure_is_in_the_clis_words() {
    let error = FolderError::Oplog(OplogError::Malformed { line: None, reason: "no op_id".to_string() });
    assert_eq!(sweep_build_failure_report(&deleted(), &error), expected("the op log could not be read or written"));
    let error = FolderError::Oplog(OplogError::Git(GitError {
        args: vec!["update-ref".into(), "--stdin".into()],
        code: Some(128),
        stderr: "fatal: lock failed\nmore details\n".into(),
    }));
    assert_eq!(
        sweep_build_failure_report(&deleted(), &error),
        expected("git failed inside the op log: git update-ref --stdin: exit code 128: fatal: lock failed\nmore details")
    );
}

#[test]
fn a_disk_probe_failure_names_the_path_and_reason() {
    let error = FolderError::DiskProbe { path: PathBuf::from("/w"), reason: "df failed".to_string() };
    assert_eq!(
        sweep_build_failure_report(&deleted(), &error),
        expected("the free disk at /w could not be read: df failed")
    );
}

#[test]
fn it_never_says_nothing_half_done_is_left() {
    let errors = [
        FolderError::Git(git_error()),
        FolderError::Io { path: PathBuf::from("/w/a"), source: std::io::Error::other("disk gone") },
    ];
    for error in errors {
        let report = sweep_build_failure_report(&deleted(), &error);
        assert!(!report.lines.iter().any(|line| line.contains("nothing half-done")), "{report:?}");
        assert_eq!(report.exit as i32, 5);
    }
}

#[test]
fn a_step_refused_lists_the_deleted_refs_then_folder_error_whys_line() {
    let error = FolderError::StepRefused { why: "git worktree remove: contains untracked files".to_string() };
    assert_eq!(
        sweep_build_failure_report(&deleted(), &error),
        expected("refused by its step: git worktree remove: contains untracked files")
    );
}

#[test]
fn lock_and_removal_reports_follow_the_deleted_refs() {
    let held = || LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord {
            start: None,
            pid: 4242,
            host: "build-7".to_string(),
            key: "join-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    };
    let lines = |last: &str| {
        vec![
            FIRST.to_string(),
            "deleted refs/wuji/replayed/gone/abc".to_string(),
            "deleted refs/t3/old".to_string(),
            last.to_string(),
        ]
    };
    let deleted_field = || {
        (
            "deleted".to_string(),
            OutValue::Texts(vec!["refs/wuji/replayed/gone/abc".to_string(), "refs/t3/old".to_string()]),
        )
    };
    let busy = Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Busy,
        outcome: "busy".to_string(),
        lines: lines(
            "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since 1763100000 \
             (unix seconds); the build dirs were not cleared",
        ),
        owner: Some("pid 4242 on build-7".to_string()),
        next: "repeat the same command later".to_string(),
        fields: vec![
            ("holder_pid".to_string(), OutValue::Number(4242)),
            ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
            ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
            ("since".to_string(), OutValue::Number(1_763_100_000)),
            deleted_field(),
        ],
    };
    let host_unknown = LockError::HostUnknown("no hostname".to_string());
    let host_unknown_line = host_unknown.to_string();
    let failed = Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: lines(&host_unknown_line),
        owner: None,
        next: "repeat the same command".to_string(),
        fields: vec![deleted_field()],
    };
    let fault = Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: lines("the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran"),
        owner: None,
        next: "report this line".to_string(),
        fields: vec![deleted_field()],
    };
    let untouched = Report {
        lines: vec![FIRST.to_string(), fault.lines[3].clone()],
        next: "report this line; nothing changed".to_string(),
        fields: vec![("deleted".to_string(), OutValue::Texts(vec![]))],
        ..fault.clone()
    };
    let rows = [
        (
            "partly removed",
            vec!["refs/t3/old".to_string()],
            FolderError::PartlyRemoved { path: PathBuf::from("/wt/a"), left: vec![PathBuf::from(".git"), PathBuf::from("build")] },
            Report {
                verb: "sweep".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec![
                    "the refs listed were deleted; clearing the idle build dirs failed".to_string(),
                    "deleted refs/t3/old".to_string(),
                    "/wt/a was partly removed: git removed its worktree entry and left .git, build".to_string(),
                    "its saved work is in its branch, but files git ignores or the snapshot leaves out are in no commit, and some may be left there".to_string(),
                ],
                owner: Some("whoever holds files in /wt/a open, or may delete them".to_string()),
                next: "copy out of /wt/a any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep".to_string(),
                fields: vec![("deleted".to_string(), OutValue::Texts(vec!["refs/t3/old".to_string()]))],
            },
        ),
        ("folder lock bad name", deleted(), FolderError::Lock(LockError::BadName("x/y".into())), fault.clone()),
        ("op log lock bad name", deleted(), FolderError::Oplog(OplogError::Lock(LockError::BadName("x/y".into()))), fault.clone()),
        ("bad name, nothing deleted", vec![], FolderError::Lock(LockError::BadName("x/y".into())), untouched.clone()),
        ("op log bad name, nothing deleted", vec![], FolderError::Oplog(OplogError::Lock(LockError::BadName("x/y".into()))), untouched),
        ("folder lock held", deleted(), FolderError::Lock(held()), busy.clone()),
        ("op log lock held", deleted(), FolderError::Oplog(OplogError::Lock(held())), busy),
        ("host unknown", deleted(), FolderError::Lock(host_unknown), failed),
        (
            "removed meanwhile",
            vec!["refs/t3/old".to_string()],
            FolderError::RemovedMeanwhile { folder: PathBuf::from("/w/fix-1") },
            Report {
                verb: "sweep".to_string(),
                exit: ExitCode::Refused,
                outcome: "folder-gone".to_string(),
                lines: vec![
                    FIRST.to_string(),
                    "deleted refs/t3/old".to_string(),
                    "/w/fix-1: the folder was removed before this run's checkout; nothing changed".to_string(),
                ],
                owner: None,
                next: "nothing to do: the folder is gone; ccwuji disk lists the folders that stand".to_string(),
                fields: vec![
                    ("folder".into(), OutValue::Text("/w/fix-1".into())),
                    ("deleted".into(), OutValue::Texts(vec!["refs/t3/old".into()])),
                ],
            },
        ),
    ];
    for (name, refs, error, expected) in rows {
        assert_eq!(sweep_build_failure_report(&refs, &error), expected, "{name}");
    }
}
