// codechi:test rit
//! folder_error_report: a refusal carries folder_error_owner's owner; NotAFolder's why, next and owner follow
//! whether the folder is the sub-verb's own; a failure folder_refusal answers keeps
//! folder_refusal's next, not failure_report's; a held op log lock is busy naming its holder.

use std::path::PathBuf;

use wuji_types::{FolderError, LockError, LockRecord, OplogError};

use super::folder_error_report;
use verbs::report::{ExitCode, OutValue, Report};

#[test]
fn a_refusal_carries_folder_error_owners_owner() {
    let rows = [
        ("zone", FolderError::ZoneBranchMissing { branch: "zone/cli".to_string() }, "the zone's coordinator"),
        (
            "remove",
            FolderError::NotAFolder { path: PathBuf::from("/w/x"), reason: "git lists no worktree there".to_string() },
            "this request",
        ),
        (
            "keep",
            FolderError::NotAFolder { path: PathBuf::from("/w/x"), reason: "git lists no worktree there".to_string() },
            "this request",
        ),
        (
            "zone",
            FolderError::NotAFolder { path: PathBuf::from("/w/x"), reason: "a file is there".to_string() },
            "whoever put /w/x there",
        ),
    ];
    for (sub, error, owner) in rows {
        assert_eq!(folder_error_report(sub, &error).owner.as_deref(), Some(owner), "{error:?}");
    }
}

/// NotAFolder on the verb's own folder (release) asks for a new request folder; on the path folder zone is making a
/// folder at, something is in the way, so it keeps the in-the-way words: the path and whoever put it there.
#[test]
fn not_a_folder_reports_by_whose_folder_it_is() {
    let rows = [
        (
            "release",
            "/w/fix-1 is not a Wuji folder: its HEAD names no branch",
            "this request",
            "ask the zone coordinator for a new request folder",
        ),
        (
            "zone",
            "/w/fix-1 is in the way and is not a Wuji folder: its HEAD names no branch",
            "whoever put /w/fix-1 there",
            "choose another path, or move what is at that path out of the way, then repeat",
        ),
    ];
    for (sub, why, owner, next) in rows {
        let error =
            FolderError::NotAFolder { path: PathBuf::from("/w/fix-1"), reason: "its HEAD names no branch".to_string() };
        assert_eq!(
            folder_error_report(sub, &error),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![why.to_string()],
                owner: Some(owner.to_string()),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{sub}"
        );
    }
}

#[test]
fn a_failure_keeps_folder_refusals_next() {
    let rows = [
        (
            FolderError::PartlyRemoved { path: PathBuf::from("/wt/a"), left: vec![PathBuf::from(".git"), PathBuf::from("build")] },
            vec![
                "/wt/a was partly removed: git removed its worktree entry and left .git, build",
                "its saved work is in its branch, but files git ignores or the snapshot leaves out are in no commit, and some may be left there",
            ],
            Some("whoever holds files in /wt/a open, or may delete them"),
            "copy out of /wt/a any file you still need, then delete it by hand (git no longer lists it as a worktree) and run ccwuji sweep",
        ),
        (
            FolderError::StepRefused { why: "git worktree remove: contains untracked files".to_string() },
            vec!["ccwuji folder remove: refused by its step: git worktree remove: contains untracked files"],
            None,
            "move what the step names out of the way, then repeat the same command",
        ),
        (
            FolderError::Io { path: PathBuf::from("/w/a"), source: std::io::Error::other("disk gone") },
            vec!["ccwuji folder remove: /w/a: disk gone"],
            None,
            "repeat the same command",
        ),
    ];
    for (error, lines, owner, next) in rows {
        assert_eq!(
            folder_error_report("remove", &error),
            Report {
                verb: "folder".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: lines.into_iter().map(str::to_string).collect(),
                owner: owner.map(str::to_string),
                next: next.to_string(),
                fields: Vec::new(),
            },
            "{error:?}"
        );
    }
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
    let report = folder_error_report("remove", &FolderError::Oplog(oplog));
    assert_eq!((report.verb.as_str(), report.exit, report.outcome.as_str()), ("folder", ExitCode::Busy, "busy"));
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

#[test]
fn a_commit_that_could_not_be_signed_is_signing_failed() {
    let signing = wuji_types::GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key");
    let report = folder_error_report("zone", &FolderError::Git(signing));
    assert_eq!(report.verb, "folder");
    assert_eq!(report.outcome, "signing-failed");
    assert_eq!(
        report.next,
        "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
         \u{FDD3}"
    );
}
