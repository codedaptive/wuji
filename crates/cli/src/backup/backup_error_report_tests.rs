// codechi:test rit
//! backup_error_report: every BackupError arm for both verbs, each PushRefusal arm with its own reason and next
//! step, in the cli's own words; never gitio's or oplog's Display texts, though an op log git failure names git's
//! args, exit code and first stderr line. A held op log lock is busy naming its holder; on backup it says the push
//! may have run, and on restore-backup that the backups were fetched but no ref was created.

use std::path::PathBuf;

use gitio::{GitError, Oid, PushRefusal};
use land::BackupError;
use oplog::{LockError, LockRecord, OpPhase, OpRecord, OpResult, OplogError};

use super::backup_error_report;
use crate::report::{ExitCode, OutValue, Report};

const BACKUP_REF: &str = "refs/wuji-backup/build-mac-02/heads/zone/cli";
const A: &str = "1111111111111111111111111111111111111111";
const B: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn record(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-7".to_string(),
        key: "land-restore-backup:build-mac-02:op-7".to_string(),
        kind: "land-restore-backup".to_string(),
        actor: "42@build-mac-02".to_string(),
        reason: "r".to_string(),
        at: 9,
        phase,
        moves: Vec::new(),
        result: Some(OpResult::Moved),
    }
}

fn refused(verb: &str, line: &str, owner: &str, next: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![line.to_string()],
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn failed(verb: &str, line: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![line.to_string()],
        owner: None,
        next: "repeat the same command".to_string(),
        fields: Vec::new(),
    }
}

fn push_refused(refusal: PushRefusal) -> Report {
    backup_error_report("backup", &BackupError::Refused { refname: BACKUP_REF.to_string(), refusal }, "origin")
}

#[test]
fn an_unreadable_host_name_is_a_failure_in_the_clis_words_for_both_verbs() {
    for verb in ["backup", "restore-backup"] {
        let error = BackupError::Host(LockError::HostUnknown("oplog host text".to_string()));
        assert_eq!(
            backup_error_report(verb, &error, "origin"),
            failed(verb, "this machine's host name could not be read")
        );
    }
}

#[test]
fn a_bad_host_on_backup_is_this_machines_host_name() {
    let error = BackupError::BadHost("a/b".to_string());
    assert_eq!(
        backup_error_report("backup", &error, "origin"),
        refused(
            "backup",
            "host \"a/b\" cannot name a backup namespace: it is empty or holds '/'",
            "this machine's host name",
            "give this machine a host name that holds no '/', then repeat the same command",
        )
    );
}

#[test]
fn a_bad_host_on_restore_backup_is_the_host_named() {
    let error = BackupError::BadHost(String::new());
    assert_eq!(
        backup_error_report("restore-backup", &error, "origin"),
        refused(
            "restore-backup",
            "host \"\" cannot name a backup namespace: it is empty or holds '/'",
            "the host named",
            "name the host as its backup is named on the remote (refs/wuji-backup/<host>/): ccwuji restore-backup \
             <host> --actor <name>",
        )
    );
}

#[test]
fn git_is_a_failure_naming_the_remote_for_both_verbs() {
    let error = BackupError::Git(GitError::refusal(vec!["ls-remote".to_string()], "fatal: gitio text"));
    assert_eq!(
        backup_error_report("backup", &error, "origin"),
        failed("backup", "git failed while reading the refs or talking to the remote origin")
    );
    assert_eq!(
        backup_error_report("restore-backup", &error, "backup-host"),
        failed("restore-backup", "git failed while reading the refs or talking to the remote backup-host")
    );
}

#[test]
fn a_stale_lease_is_refused_and_the_next_step_repeats() {
    assert_eq!(
        push_refused(PushRefusal::StaleLease),
        refused(
            "backup",
            "the remote origin refused to move refs/wuji-backup/build-mac-02/heads/zone/cli: it moved on the \
             remote since it was listed",
            "the remote origin",
            "repeat the same command; it lists the backup afresh",
        )
    );
}

#[test]
fn a_non_fast_forward_is_refused_and_the_next_step_clears_the_remote() {
    assert_eq!(
        push_refused(PushRefusal::NonFastForward),
        refused(
            "backup",
            "the remote origin refused to move refs/wuji-backup/build-mac-02/heads/zone/cli: the move is not a \
             fast-forward",
            "the remote origin",
            "clear what the remote origin refuses for refs/wuji-backup/, then repeat the same command",
        )
    );
}

#[test]
fn a_hook_is_refused_and_the_next_step_clears_the_remote() {
    assert_eq!(
        push_refused(PushRefusal::Hook),
        refused(
            "backup",
            "the remote origin refused to move refs/wuji-backup/build-mac-02/heads/zone/cli: a hook on the remote \
             declined it",
            "the remote origin",
            "clear what the remote origin refuses for refs/wuji-backup/, then repeat the same command",
        )
    );
}

#[test]
fn another_refusal_quotes_gits_summary_and_the_next_step_clears_the_remote() {
    assert_eq!(
        push_refused(PushRefusal::Other("[remote rejected] (unpacker error)".to_string())),
        refused(
            "backup",
            "the remote origin refused to move refs/wuji-backup/build-mac-02/heads/zone/cli: git's summary was \
             [remote rejected] (unpacker error)",
            "the remote origin",
            "clear what the remote origin refuses for refs/wuji-backup/, then repeat the same command",
        )
    );
}

#[test]
fn a_refusal_on_restore_backup_names_that_verb_and_its_remote() {
    let error = BackupError::Refused { refname: BACKUP_REF.to_string(), refusal: PushRefusal::Hook };
    assert_eq!(
        backup_error_report("restore-backup", &error, "backup-host"),
        refused(
            "restore-backup",
            "the remote backup-host refused to move refs/wuji-backup/build-mac-02/heads/zone/cli: a hook on the \
             remote declined it",
            "the remote backup-host",
            "clear what the remote backup-host refuses for refs/wuji-backup/, then repeat the same command",
        )
    );
}

#[test]
fn oplog_is_a_failure_in_the_clis_words() {
    let error = BackupError::Oplog(OplogError::Malformed { line: Some(3), reason: "oplog text".to_string() });
    assert_eq!(
        backup_error_report("restore-backup", &error, "origin"),
        failed("restore-backup", "the op log could not be read or written")
    );
    let error = BackupError::Oplog(OplogError::Git(GitError {
        args: vec!["update-ref".to_string(), "--stdin".to_string()],
        code: Some(128),
        stderr: "fatal: cannot lock ref 'refs/heads/x'\n".to_string(),
    }));
    let lines = vec![
        "git failed inside the op log".to_string(),
        "git update-ref --stdin exited 128: fatal: cannot lock ref 'refs/heads/x'".to_string(),
    ];
    assert_eq!(
        backup_error_report("restore-backup", &error, "origin"),
        Report { lines, ..failed("restore-backup", "") }
    );
}

#[test]
fn a_failed_op_is_refused_naming_its_op_id() {
    let error = BackupError::OpFailed(record(OpPhase::Failed));
    assert_eq!(
        backup_error_report("restore-backup", &error, "origin"),
        refused(
            "restore-backup",
            "op op-7 moved nothing: a local ref was not at its expected value",
            "the local refs",
            "repeat the same command; it reads the refs afresh",
        )
    );
}

#[test]
fn a_repeated_op_is_refused_naming_its_key() {
    let error = BackupError::OpRepeated(record(OpPhase::Done));
    assert_eq!(
        backup_error_report("restore-backup", &error, "origin"),
        refused(
            "restore-backup",
            "op key land-restore-backup:build-mac-02:op-7 is already done in the op log, so nothing moved",
            "the op log",
            "repeat the same command",
        )
    );
}

#[test]
fn an_open_intent_is_refused_naming_its_op_id() {
    let error = BackupError::IntentOpen(record(OpPhase::Intent));
    let report = backup_error_report("backup", &error, "origin");
    assert_eq!(
        report,
        refused(
            "backup",
            "op op-7 is an open land-backup intent with this run's key, so nothing was pushed",
            "this repository's backup",
            "ccwuji backup",
        )
    );
    assert!(!format!("{report:?}").contains(&error.to_string()));
}

#[test]
fn a_held_op_log_lock_is_busy_and_says_what_each_verb_already_did() {
    let error = || {
        BackupError::Oplog(OplogError::Lock(LockError::Held {
            path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
            holder: LockRecord {
                start: None,
                pid: 4242,
                host: "build-7".to_string(),
                key: "join-a1b2".to_string(),
                since: 1_763_100_000,
            },
            removed_guards: Vec::new(),
        }))
    };
    let busy = |verb: &str, end: &str| Report {
        verb: verb.to_string(),
        exit: ExitCode::Busy,
        outcome: "busy".to_string(),
        lines: vec![format!(
            "the lock /r/.git/wuji/locks/oplog.lock is held by pid 4242 on build-7 for op join-a1b2 since 1763100000 \
             (unix seconds); {end}"
        )],
        owner: Some("pid 4242 on build-7".to_string()),
        next: "repeat the same command later".to_string(),
        fields: vec![
            ("holder_pid".to_string(), OutValue::Number(4242)),
            ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
            ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
            ("since".to_string(), OutValue::Number(1_763_100_000)),
        ],
    };
    let rows = [
        ("backup", busy("backup", "the push may have run; a repeat settles its intent")),
        (
            "restore-backup",
            busy(
                "restore-backup",
                "the backups of the refs to restore were fetched under refs/wuji-backup/; none of those refs was \
                 created",
            ),
        ),
    ];
    for (verb, expected) in rows {
        assert_eq!(backup_error_report(verb, &error(), "origin"), expected, "{verb}");
    }
}

#[test]
fn a_protected_ref_is_refused_naming_the_ref_and_its_protector() {
    let protected = |new: &str| BackupError::Oplog(OplogError::Protected {
        refname: "refs/heads/main".to_string(),
        current: Some(oid(A)),
        new: oid(new),
        by: "the publish guard".to_string(),
    });
    let next = "find what moved refs/heads/main with ccwuji log --ref refs/heads/main, then repeat";
    let owner = "whoever publishes this repository";
    assert_eq!(
        backup_error_report("backup", &protected(B), "origin"),
        refused(
            "backup",
            "refs/heads/main is protected by the publish guard: moving it from \
             1111111111111111111111111111111111111111 to 2222222222222222222222222222222222222222 is not a \
             fast-forward, so nothing moved",
            owner,
            next,
        )
    );
    assert_eq!(
        backup_error_report("backup", &protected(&"0".repeat(40)), "origin"),
        refused("backup", "refs/heads/main is protected by the publish guard: deleting it is refused", owner, next)
    );
}
