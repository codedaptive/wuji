//! commit_files_error_report: NotLanding, NotLanded and FolderOffTip refused in the cli's own words, owned by
//! integration; Paths through commit_paths_error_report; a busy op log lock busy with the commit written and pending;
//! every other Land through land_error_report, under commit-files.

use std::path::PathBuf;

use gitio::{GitError, Oid};
use land::{CommitFilesError, LandError};
use oplog::{LockError, LockRecord, OplogError};
use snapshot::CommitPathsError;

use super::commit_files_error_report;
use crate::report::{ExitCode, OutValue, Report};

const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";
const OFF_TIP_NEXT: &str = "repeat the landing verb that last moved integration (ccwuji land, ccwuji back-out or ccwuji publish \
                            finish a stopped integration folder move), then ccwuji commit-files again";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn report(exit: ExitCode, outcome: &str, lines: &[&str], owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "commit-files".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn refused(line: &str, next: &str) -> Report {
    let lines = [line, "nothing was written and no ref moved"];
    report(ExitCode::Refused, "refused", &lines, Some("refs/heads/integ"), next)
}

#[test]
fn each_error_is_reported_in_the_clis_words() {
    for (error, expected) in [
        (
            CommitFilesError::NotLanding,
            refused(
                "no landing is in flight on integ: nothing has landed since the last publish",
                "ccwuji land <commit> --actor <name> lands a squash; then commit-files adds to that landing",
            ),
        ),
        (
            CommitFilesError::NotLanded { landed: oid(A), integration: oid(B) },
            refused(
                "the landing state names 1111111111111111111111111111111111111111, but integration is at \
                 2222222222222222222222222222222222222222",
                "find the op that moved it with ccwuji log --ref refs/heads/integ, then ccwuji restore <op id> \
                 refs/heads/integ --actor <name>",
            ),
        ),
        (
            CommitFilesError::FolderOffTip { folder: Some(oid(A)), integration: oid(B) },
            refused(
                "the integration folder stands on 1111111111111111111111111111111111111111, not on integration's \
                 tip 2222222222222222222222222222222222222222",
                OFF_TIP_NEXT,
            ),
        ),
        (
            CommitFilesError::FolderOffTip { folder: None, integration: oid(B) },
            refused(
                "the integration folder stands on no commit, not on integration's tip \
                 2222222222222222222222222222222222222222",
                OFF_TIP_NEXT,
            ),
        ),
        (
            CommitFilesError::Paths(CommitPathsError::Absolute { path: PathBuf::from("/x") }),
            report(
                ExitCode::Refused,
                "refused",
                &["/x is absolute; paths are named relative to the folder", "nothing was written and no ref moved"],
                None,
                "name paths inside the folder, relative to its top",
            ),
        ),
        (
            CommitFilesError::Land(LandError::Git(GitError::refusal(Vec::new(), "gitio text"))),
            report(
                ExitCode::Failure,
                "failed",
                &["git failed while reading or moving integration"],
                None,
                "repeat the same command",
            ),
        ),
    ] {
        assert_eq!(commit_files_error_report(&error, "integ"), expected, "{error:?}");
    }
}

#[test]
fn a_held_op_log_lock_is_busy_with_the_commit_written_and_pending() {
    let error = CommitFilesError::Land(LandError::Oplog(OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord { pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 },
        removed_guards: Vec::new(),
    })));
    assert_eq!(
        commit_files_error_report(&error, "integ"),
        Report {
            verb: "commit-files".to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: vec![
                "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since \
                 1763100000 (unix seconds); the commit was written and the landing state names it as pending; \
                 integration did not move"
                    .to_string()
            ],
            owner: Some("pid 4242 on build-7".to_string()),
            next: "repeat the same command later".to_string(),
            fields: vec![
                ("holder_pid".to_string(), OutValue::Number(4242)),
                ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
                ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
                ("since".to_string(), OutValue::Number(1_763_100_000)),
            ],
        }
    );
}
