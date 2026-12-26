// codechi:test zut

use std::path::PathBuf;

use wuji_types::{FolderError, LockError, LockRecord, Oid, OplogError};

use super::move_refusal_report;
use verbs::report::{ExitCode, Holder, OutValue, Report};

const OLD: &str = "1111111111111111111111111111111111111111";
const NEW: &str = "2222222222222222222222222222222222222222";
const ELSE: &str = "3333333333333333333333333333333333333333";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn before() -> Vec<String> {
    vec!["rebased: refs/heads/req/core/fix-1 moved".to_string()]
}

#[test]
fn files_in_the_way_are_listed_and_the_next_join_finishes() {
    let error = FolderError::MoveRefused {
        path: PathBuf::from("/w/fix-1"),
        paths: vec![PathBuf::from("src/a.rs"), PathBuf::from("b.txt")],
    };
    assert_eq!(
        move_refusal_report(&error, before(), None, Holder::Request),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                "rebased: refs/heads/req/core/fix-1 moved".to_string(),
                "the folder could not move; these files stand in the way:".to_string(),
                "  src/a.rs".to_string(),
                "  b.txt".to_string(),
                "the request branch already stands at the new tip; the next ccwuji join, ccwuji resolve, ccwuji save or ccwuji undo finishes the move first".to_string(),
            ],
            owner: Some("this request's folder".to_string()),
            next: "move those files out of the way, then ccwuji join".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn a_move_refusal_puts_the_preceding_snapshot_move_first() {
    let error = FolderError::MoveRefused {
        path: PathBuf::from("/w/fix-1"),
        paths: vec![PathBuf::from("src/a.rs")],
    };
    assert_eq!(
        move_refusal_report(&error, before(), Some("the snapshot ref moved as the work was saved first"), Holder::Request),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                "the snapshot ref moved as the work was saved first".to_string(),
                "rebased: refs/heads/req/core/fix-1 moved".to_string(),
                "the folder could not move; these files stand in the way:".to_string(),
                "  src/a.rs".to_string(),
                "the request branch already stands at the new tip; the next ccwuji join, ccwuji resolve, ccwuji save or ccwuji undo finishes the move first".to_string(),
            ],
            owner: Some("this request's folder".to_string()),
            next: "move those files out of the way, then ccwuji join".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn a_branch_elsewhere_is_put_back() {
    let error = FolderError::BranchElsewhere {
        branch: "refs/heads/req/core/fix-1".to_string(),
        at: Some(oid(ELSE)),
        old: oid(OLD),
        new: oid(NEW),
    };
    assert_eq!(
        move_refusal_report(&error, Vec::new(), None, Holder::Request),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec!["branch refs/heads/req/core/fix-1 is at 3333333333333333333333333333333333333333, neither \
                         the move's old tip 1111111111111111111111111111111111111111 nor its new tip \
                         2222222222222222222222222222222222222222"
                .to_string()],
            owner: Some("this request's folder".to_string()),
            next: "put the request branch back where Wuji left it, then ccwuji join".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn a_folders_refusal_is_refused_with_folder_refusals_next_after_the_lines_before() {
    let error = FolderError::NotSaved { path: PathBuf::from("/w/fix-1") };
    assert_eq!(
        move_refusal_report(&error, before(), None, Holder::Request),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                "rebased: refs/heads/req/core/fix-1 moved".to_string(),
                "/w/fix-1 holds work that is not saved".to_string(),
            ],
            owner: Some("this request's folder".to_string()),
            next: "repeat once the folder's work is saved".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn a_partly_removed_folder_fails_and_is_never_refused() {
    let error = FolderError::PartlyRemoved {
        path: PathBuf::from("/w/fix-1"),
        left: vec![PathBuf::from(".git"), PathBuf::from("build")],
    };
    for lines in [before(), Vec::new()] {
        let report = move_refusal_report(&error, lines, None, Holder::Request);
        assert_eq!(report.exit, ExitCode::Failure);
        assert_eq!(report.outcome, "failed");
    }
}

#[test]
fn a_folder_removed_meanwhile_reports_folder_gone_after_the_snapshot_move() {
    let error = FolderError::RemovedMeanwhile { folder: PathBuf::from("/w/fix-1") };
    assert_eq!(
        move_refusal_report(&error, Vec::new(), Some("the snapshot ref moved as the work was saved first"), Holder::Request),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Refused,
            outcome: "folder-gone".to_string(),
            lines: vec![
                "the snapshot ref moved as the work was saved first".to_string(),
                "/w/fix-1: the folder was removed before this run's checkout; nothing changed".to_string(),
            ],
            owner: Some("this request's folder".to_string()),
            next: "nothing to do: the folder is gone; ccwuji disk lists the folders that stand".to_string(),
            fields: vec![("folder".into(), OutValue::Text("/w/fix-1".into()))],
        }
    );
}

#[test]
fn a_branch_at_no_commit_says_no_commit() {
    let error = FolderError::BranchElsewhere {
        branch: "refs/heads/req/core/fix-1".to_string(),
        at: None,
        old: oid(OLD),
        new: oid(NEW),
    };
    assert_eq!(
        move_refusal_report(&error, before(), None, Holder::Request),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                "rebased: refs/heads/req/core/fix-1 moved".to_string(),
                "branch refs/heads/req/core/fix-1 is at no commit, neither the move's old tip \
                 1111111111111111111111111111111111111111 nor its new tip 2222222222222222222222222222222222222222"
                    .to_string(),
            ],
            owner: Some("this request's folder".to_string()),
            next: "put the request branch back where Wuji left it, then ccwuji join".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn a_folders_variant_is_refused_with_the_cli_line_not_folders_text() {
    let error =
        FolderError::NotAFolder { path: PathBuf::from("/w/fix-1"), reason: "its HEAD names no branch".to_string() };
    let rows = [
        (Holder::Request, "this request", "ask the zone coordinator for a new request folder"),
        (Holder::Checkout, "this checkout", "make the checkout again with ccwuji folder new"),
    ];
    for (holder, owner, next) in rows {
        assert_eq!(
            move_refusal_report(&error, before(), None, holder),
            Report {
                verb: "join".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    "rebased: refs/heads/req/core/fix-1 moved".to_string(),
                    "/w/fix-1 is not a Wuji folder: its HEAD names no branch".to_string(),
                ],
                owner: Some(owner.to_string()),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{holder:?}"
        );
    }
}

#[test]
fn a_zone_folder_is_owned_by_the_zones_coordinator() {
    let error = FolderError::ZoneFolder { path: PathBuf::from("/w/core"), zone: "core".to_string() };
    assert_eq!(move_refusal_report(&error, before(), None, Holder::Request).owner.as_deref(), Some("the zone's coordinator"));
}

#[test]
fn a_free_disk_that_cannot_be_read_fails_with_its_path_and_reason() {
    let error = FolderError::DiskProbe { path: PathBuf::from("/w"), reason: "statfs failed".to_string() };
    assert_eq!(
        move_refusal_report(&error, before(), None, Holder::Request),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Failure,
            outcome: "failed".to_string(),
            lines: vec![
                "rebased: refs/heads/req/core/fix-1 moved".to_string(),
                "the free disk at /w could not be read: statfs failed".to_string(),
            ],
            owner: None,
            next: "repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
}

#[test]
fn a_held_lock_of_the_op_log_or_of_folders_is_busy_naming_the_holder_after_the_lines_before() {
    let held = |path: &str| LockError::Held {
        path: PathBuf::from(path),
        holder: LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 },
        removed_guards: Vec::new(),
    };
    let bad_name = FolderError::Lock(LockError::BadName("x/y".into()));
    let bad = move_refusal_report(&bad_name, before(), Some("the snapshot ref moved as the work was saved first"), Holder::Request);
    assert_eq!(bad.exit, ExitCode::Failure);
    assert_eq!(bad.outcome, "failed");
    assert_eq!(bad.lines, vec!["the snapshot ref moved as the work was saved first", "rebased: refs/heads/req/core/fix-1 moved", "the folder id \"x/y\" cannot name a lock file: folders makes every id within the rule, so this is a Wuji fault; nothing ran"]);
    assert_eq!(bad.next, "report this line");
    assert_eq!(move_refusal_report(&bad_name, vec![], None, Holder::Request).next, "report this line; nothing changed");
    let rows = vec![
        (
            "op log lock",
            FolderError::Oplog(OplogError::Lock(held("/r/.git/wuji/locks/oplog.lock"))),
            "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since 1763100000 \
             (unix seconds); the folder move did not run",
        ),
        (
            "folders lock",
            FolderError::Lock(held("/r/.git/wuji/locks/folders.lock")),
            "the lock /r/.git/wuji/locks/folders.lock is held by pid 4242 on build-7 for op join-a1b2 since 1763100000 \
             (unix seconds); the folder move did not run",
        ),
    ];
    for (name, error, line) in rows {
        assert_eq!(
            move_refusal_report(&error, before(), Some("the snapshot ref moved as the work was saved first"), Holder::Request),
            Report {
                verb: "join".to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec![
                    "the snapshot ref moved as the work was saved first".to_string(),
                    "rebased: refs/heads/req/core/fix-1 moved".to_string(),
                    line.to_string(),
                ],
                owner: Some("pid 4242 on build-7".to_string()),
                next: "repeat the same command later".to_string(),
                fields: vec![
                    ("holder_pid".to_string(), OutValue::Number(4242)),
                    ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
                    ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
                    ("since".to_string(), OutValue::Number(1_763_100_000)),
                ],
            },
            "{name}"
        );
    }
}
