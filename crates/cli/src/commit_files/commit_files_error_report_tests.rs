// codechi:test rit
//! commit_files_error_report: NotLanding, NotLanded and FolderOffTip refused in the cli's own words, owned by
//! integration; Paths through commit_paths_error_report; a busy op log lock busy with the commit written and pending;
//! every other Land through land_error_report, under commit-files. Each next is compared as a POSIX shell prints it
//! (fill_next_words with shell_word_for for POSIX).

use std::path::PathBuf;

use wuji_types::{CommitFilesError, CommitPathsError, GitError, LandError, LockError, LockRecord, Oid, OplogError};

use super::commit_files_error_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, OutValue, Report};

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
    for (branch, error, expected) in [
        (
            "integ",
            CommitFilesError::NotLanding,
            refused(
                "no landing is in flight on integ: nothing has landed since the last publish",
                "ccwuji land <commit> --actor <name> lands a squash; then commit-files adds to that landing",
            ),
        ),
        (
            "integ",
            CommitFilesError::NotLanded { landed: oid(A), integration: oid(B) },
            refused(
                "the landing state names 1111111111111111111111111111111111111111, but integration is at \
                 2222222222222222222222222222222222222222",
                "find the op that moved it with ccwuji log --ref refs/heads/integ, then ccwuji restore <op id> \
                 refs/heads/integ --actor <name>",
            ),
        ),
        (
            "integ",
            CommitFilesError::FolderOffTip { folder: Some(oid(A)), integration: oid(B) },
            refused(
                "the integration folder stands on 1111111111111111111111111111111111111111, not on integration's \
                 tip 2222222222222222222222222222222222222222",
                OFF_TIP_NEXT,
            ),
        ),
        (
            "integ",
            CommitFilesError::FolderOffTip { folder: None, integration: oid(B) },
            refused(
                "the integration folder stands on no commit, not on integration's tip \
                 2222222222222222222222222222222222222222",
                OFF_TIP_NEXT,
            ),
        ),
        (
            "integ",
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
            "integ",
            CommitFilesError::Land(LandError::Git(GitError {
                args: vec!["update-ref".into(), "refs/heads/integ".into(), "abc".into()],
                code: Some(128),
                stderr: "fatal: update text 5521\nsecond line\n".into(),
            })),
            report(
                ExitCode::Failure,
                "failed",
                &[
                    "git failed while reading or moving integration: git update-ref refs/heads/integ abc: exit code 128: fatal: update text 5521\nsecond line",
                ],
                None,
                "repeat the same command",
            ),
        ),
        (
            "a b",
            CommitFilesError::NotLanded { landed: oid(A), integration: oid(B) },
            report(
                ExitCode::Refused,
                "refused",
                &[
                    "the landing state names 1111111111111111111111111111111111111111, but integration is at \
                     2222222222222222222222222222222222222222",
                    "nothing was written and no ref moved",
                ],
                Some("refs/heads/a b"),
                "find the op that moved it with ccwuji log --ref 'refs/heads/a b', then ccwuji restore <op id> \
                 'refs/heads/a b' --actor <name>",
            ),
        ),
    ] {
        let mut actual = commit_files_error_report(&error, branch);
        actual.next = fill_next_words(&actual.next, |word| shell_word_for(word, false));
        assert_eq!(actual, expected, "{branch} {error:?}");
    }
}

#[test]
fn a_held_op_log_lock_is_busy_with_the_commit_written_and_pending() {
    let error = CommitFilesError::Land(LandError::Oplog(OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-a1b2".to_string(), since: 1_763_100_000 },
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
