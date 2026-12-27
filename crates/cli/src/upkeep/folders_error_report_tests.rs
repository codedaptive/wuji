// codechi:test zut

use std::path::PathBuf;

use wuji_types::{FolderError, GitError, LockError, LockRecord, OplogError, RecordError};

use super::folders_error_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, OutValue, Report};

fn report(verb: &str, exit: ExitCode, outcome: &str, lines: &[&str], next: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: None,
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn refused(verb: &str, lines: &[&str], next: &str) -> Report {
    report(verb, ExitCode::Refused, "refused", lines, next)
}

fn failed(verb: &str, what: &str) -> Report {
    report(verb, ExitCode::Failure, "failed", &[what], "repeat the same command")
}

fn git_error() -> GitError {
    GitError {
        args: vec!["update-ref".to_string(), "--stdin".to_string()],
        code: Some(128),
        stderr: "fatal: gitio text 5521".to_string(),
    }
}

#[test]
fn an_extra_ref_refused_names_the_ref_to_drop_from_the_same_command() {
    let error =
        FolderError::ExtraRefRefused { refname: "refs/heads/main".to_string(), reason: "is protected".to_string() };
    assert_eq!(
        folders_error_report("sweep", &error),
        refused(
            "sweep",
            &["extra ref refs/heads/main is protected"],
            "ccwuji sweep with the same words without --ref refs/heads/main, with --actor <name>",
        )
    );
}

#[test]
fn an_extra_ref_refused_names_the_verb_it_came_from() {
    let rows = [
        ("disk", "refs/t3/x", "ccwuji disk with the same words without --ref refs/t3/x, with --actor <name>"),
        (
            "sweep",
            "refs/heads/it's",
            "ccwuji sweep with the same words without --ref 'refs/heads/it'\\''s', with --actor <name>",
        ),
    ];
    for (verb, refname, next) in rows {
        let error =
            FolderError::ExtraRefRefused { refname: refname.to_string(), reason: "is not a full ref name".to_string() };
        let got = folders_error_report(verb, &error).next;
        assert_eq!(fill_next_words(&got, |word| shell_word_for(word, false)), next, "{refname}");
    }
}

#[test]
fn a_ref_moved_is_refused_and_repeated() {
    let error = FolderError::RefMoved { refname: "refs/wuji/replayed/core/x".to_string(), at: None };
    assert_eq!(
        folders_error_report("sweep", &error),
        refused(
            "sweep",
            &["ref refs/wuji/replayed/core/x moved while it was being deleted; it is now at no commit; nothing was \
               deleted"],
            "repeat the same command",
        )
    );
}

#[test]
fn io_is_a_failure_with_its_path_and_folder_refusals_next() {
    let error = FolderError::Io { path: PathBuf::from("/w/a"), source: std::io::Error::other("disk gone") };
    assert_eq!(
        folders_error_report("disk", &error),
        report(
            "disk",
            ExitCode::Failure,
            "failed",
            &["/w/a: disk gone"],
            "repeat the same command",
        )
    );
}

#[test]
fn a_record_wuji_does_not_write_is_refused_with_its_reason() {
    let error = FolderError::Record {
        path: PathBuf::from("/w/a/.git"),
        error: RecordError { reason: "no key kind".to_string() },
    };
    assert_eq!(
        folders_error_report("disk", &error),
        refused(
            "disk",
            &["/w/a/.git: the folder record is not one Wuji writes: no key kind"],
            "make the folder again at another path with ccwuji folder zone <zone> <path> --actor <name> or ccwuji \
             folder request <zone> <request> <path> --paths <path>... --actor <name>",
        )
    );
}

#[test]
fn a_missing_zone_branch_is_refused_with_folder_refusals_next_owned_by_the_zones_coordinator() {
    let error = FolderError::ZoneBranchMissing { branch: "zone/core".to_string() };
    assert_eq!(
        folders_error_report("sweep", &error),
        Report {
            owner: Some("the zone's coordinator".to_string()),
            ..refused(
                "sweep",
                &["zone branch zone/core does not exist"],
                "ccwuji folder zone <zone> <path> --start <commit> --actor <name>, then repeat",
            )
        }
    );
}

#[test]
fn a_checkout_not_on_its_parent_is_refused() {
    let error = FolderError::NotOnParent {
        path: PathBuf::from("/w/fix"),
        branch: "refs/heads/feature/x".to_string(),
        parent: "refs/heads/topic/a".to_string(),
    };
    for verb in ["sweep", "uninit"] {
        let got = folders_error_report(verb, &error);
        assert_eq!(got.exit, ExitCode::Refused, "{verb}");
        assert_eq!(got.outcome, "refused", "{verb}");
        assert_eq!(got.next, "repeat once the checkout has joined its parent", "{verb}");
        assert_eq!(got.owner.as_deref(), Some("this checkout"), "{verb}");
        assert_eq!(
            got.lines,
            ["branch feature/x of /w/fix is not contained in topic/a, and its changes are not on it"],
            "{verb}"
        );
    }
}

#[test]
fn a_folder_removed_meanwhile_is_folder_gone() {
    let error = FolderError::RemovedMeanwhile { folder: PathBuf::from("/w/fix-1") };
    assert_eq!(
        folders_error_report("sweep", &error),
        Report {
            fields: vec![("folder".into(), OutValue::Text("/w/fix-1".into()))],
            ..report(
                "sweep",
                ExitCode::Refused,
                "folder-gone",
                &["/w/fix-1: the folder was removed before this run's checkout; nothing changed"],
                "nothing to do: the folder is gone; ccwuji disk lists the folders that stand",
            )
        }
    );
}

#[test]
fn checkout_errors_are_refused_with_folder_refusals_next() {
    let rows = [
        (
            FolderError::ParentMissing { parent: "refs/heads/main".to_string() },
            "main does not exist",
            "repeat once the parent branch exists",
        ),
        (
            FolderError::CheckoutFolder { path: PathBuf::from("/w/a") },
            "/w/a is a Wuji checkout, which has no zone, request or attempt",
            "widen, narrow or remove it, or run its own verbs",
        ),
    ];
    for (error, line, next) in rows {
        assert_eq!(folders_error_report("sweep", &error), refused("sweep", &[line], next), "{error:?}");
    }
}

/// Disk and sweep have no folder of their own, so a NotAFolder is a path in the way: its why, the
/// choose-another-path next and whoever put the path there.
#[test]
fn not_a_folder_is_a_path_in_the_way() {
    let error = FolderError::NotAFolder { path: PathBuf::from("/w/x"), reason: "a file is there".to_string() };
    assert_eq!(
        folders_error_report("sweep", &error),
        Report {
            owner: Some("whoever put /w/x there".to_string()),
            ..refused(
                "sweep",
                &["/w/x is in the way and is not a Wuji folder: a file is there"],
                "choose another path, or move what is at that path out of the way, then repeat",
            )
        }
    );
}

#[test]
fn git_is_a_failure_in_the_clis_words() {
    assert_eq!(
        folders_error_report("sweep", &FolderError::Git(git_error())),
        failed("sweep", "ccwuji sweep: a git run failed")
    );
}

#[test]
fn git_never_prints_gitios_text() {
    for verb in ["disk", "sweep"] {
        let printed = format!("{:?}", folders_error_report(verb, &FolderError::Git(git_error())));
        assert!(!printed.contains("5521"), "{printed}");
        assert!(!printed.contains("update-ref"), "{printed}");
    }
}

#[test]
fn oplog_is_a_failure_in_the_clis_words() {
    let error = FolderError::Oplog(OplogError::Malformed { line: None, reason: "no op_id".to_string() });
    let report = folders_error_report("disk", &error);
    assert_eq!(report, failed("disk", "ccwuji disk: the op log could not be read or written"));
    assert!(!format!("{report:?}").contains("malformed op data"), "{report:?}");
    let error = FolderError::Oplog(OplogError::Git(GitError {
        args: vec!["update-ref".into(), "--stdin".into()],
        code: Some(128),
        stderr: "fatal: lock failed\nmore details\n".into(),
    }));
    assert_eq!(
        folders_error_report("disk", &error),
        failed("disk", "git failed inside the op log: git update-ref --stdin: exit code 128: fatal: lock failed\nmore details")
    );
}

#[test]
fn disk_probe_is_a_failure_naming_the_path_and_reason() {
    let error = FolderError::DiskProbe { path: PathBuf::from("/w"), reason: "df failed".to_string() };
    assert_eq!(
        folders_error_report("disk", &error),
        failed("disk", "ccwuji disk: the free disk at /w could not be read: df failed")
    );
}

#[test]
fn a_held_lock_is_busy_as_lock_report_words_it() {
    let error = FolderError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/folders.lock"),
        holder: LockRecord {
            start: None,
            pid: 4242,
            host: "build-7".to_string(),
            key: "sweep-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    });
    assert_eq!(
        folders_error_report("sweep", &error),
        Report {
            verb: "sweep".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec!["the lock /r/.git/wuji/locks/folders.lock is held by pid 4242 on build-7 for op sweep-a1b2 \
                         since 1763100000 (unix seconds); nothing ran"
                .to_string()],
            owner: Some("pid 4242 on build-7".to_string()),
            next: "repeat the same command later".to_string(),
            fields: vec![
                ("holder_pid".to_string(), OutValue::Number(4242)),
                ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
                ("holder_key".to_string(), OutValue::Text("sweep-a1b2".to_string())),
                ("since".to_string(), OutValue::Number(1_763_100_000)),
            ],
        }
    );
}

#[test]
fn folder_unreachable_is_refused_and_step_refused_failed_with_folder_refusals_next() {
    let partly_removed = FolderError::PartlyRemoved {
        path: PathBuf::from("/wt/a"), left: vec![PathBuf::from(".git"), PathBuf::from("build")],
    };
    assert_eq!(folders_error_report("sweep", &partly_removed), Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![
            "/wt/a was partly removed: git removed its worktree entry and left .git, build".to_string(),
            "its saved work is in its branch, but files git ignores or the snapshot leaves out are in no commit, and some may be left there".to_string(),
        ],
        owner: Some("whoever holds files in /wt/a open, or may delete them".to_string()),
        next: "copy out of /wt/a any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep".to_string(),
        fields: Vec::new(),
    });
    let unreachable = FolderError::FolderUnreachable {
        path: PathBuf::from("/v/fix"),
        why: "/v is on volume 9, the record names 7".to_string(),
    };
    assert_eq!(
        folders_error_report("sweep", &unreachable),
        refused(
            "sweep",
            &["/v/fix cannot be reached: /v is on volume 9, the record names 7", "nothing changed"],
            "reach the volume it was on, then repeat; if it was deleted from a volume that came back under another \
             identity, unlock and prune it by hand (git worktree unlock /v/fix, git worktree prune) and the next \
             ccwuji sweep --actor <name> deletes its joined branch",
        )
    );
    let step = FolderError::StepRefused { why: "git worktree remove: contains untracked files".to_string() };
    assert_eq!(
        folders_error_report("sweep", &step),
        report(
            "sweep",
            ExitCode::Failure,
            "failed",
            &["refused by its step: git worktree remove: contains untracked files"],
            "move what the step names out of the way, then repeat the same command",
        )
    );
}

#[test]
fn a_held_op_log_lock_is_busy_naming_its_holder() {
    let oplog = OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord {
            start: None,
            pid: 4242,
            host: "build-7".to_string(),
            key: "join-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    });
    let shown = oplog.to_string();
    let report = folders_error_report("sweep", &FolderError::Oplog(oplog));
    assert_eq!((report.verb.as_str(), report.exit, report.outcome.as_str()), ("sweep", ExitCode::Busy, "busy"));
    assert_eq!(report.owner.as_deref(), Some("pid 4242 on build-7"));
    assert_eq!(report.next, "repeat the same command later");
    assert_eq!(
        report.fields,
        vec![
            ("holder_pid".to_string(), OutValue::Number(4242)),
            ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
            ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
            ("since".to_string(), OutValue::Number(1_763_100_000)),
        ]
    );
    assert!(!format!("{report:?}").contains(&shown), "{report:?}");
}
