//! The report of a `ccwuji backup` or `ccwuji restore-backup` that land refused, in the cli's own words: land's,
//! gitio's and oplog's Display texts are never printed; only a host, a refname, the remote, an op id or key, git's
//! summary of a push refusal it did not classify, and through oplog_failure_report, for the Oplog arm's git failure
//! the GitError's args, exit code and first stderr line, and for a protected ref its refname, oids and protector,
//! are.
//! An op log lock error is busy_lock_report's report, which prints oplog's own text only for a lock error it has no
//! words for (any other lock error).

use gitio::PushRefusal;
use land::BackupError;
use oplog::OplogError;

use crate::landing::{landing_refusal, oplog_failure_report};
use crate::lock::busy_lock_report;
use crate::report::{failure_report, Report};

const BACKUP: &str = "backup";
const RESTORE: &str = "restore-backup";
/// Backup's op-log writes are a leftover intent's close before the push, the open of its own intent and its close
/// after the push; the error does not say which one met the lock, so the push may already have run.
const MAY_HAVE_RUN: &str = "the push may have run; a repeat settles its intent";
/// Restore-backup's one op-log write is its apply, which runs only after the backups of the refs to create were
/// fetched to their refs/wuji-backup/ names here.
const FETCHED: &str = "the backups of the refs to restore were fetched under refs/wuji-backup/; none of those refs was \
                       created";

/// `verb` is "backup" or "restore-backup"; `remote` is the remote the verb talked to.
/// - Host, Git: failure_report (exit 5) naming what failed; Git names the remote.
/// - Oplog with a Lock: busy_lock_report, so a held, taken-over or contended op log lock is busy (exit 4), a held one
///   naming its holder. On backup its line ends that the push may have run and a repeat settles its intent, since
///   the error does not say which op-log write met the lock: a leftover intent's close before the push, the open, or
///   the close after it. On restore-backup it ends that the backups of the refs to restore were fetched under
///   refs/wuji-backup/ and none of those refs was created: the op that creates them runs after the fetches. Any
///   other lock error is lock_report's.
/// - Every other Oplog: oplog_failure_report; a git failure is exit 5 naming git's args, exit code and first stderr
///   line; a protected ref is refused (exit 3) naming the ref and its protector; any other is exit 5.
/// - BadHost: refused; on restore-backup the host named is the owner and the next step names it again; on backup
///   this machine's host name is the owner and the next step renames the machine.
/// - Refused: refused, why the remote refused to move the backup ref; a stale lease is repeated, the other refusals
///   are cleared on the remote first.
/// - OpFailed, OpRepeated: refused, naming the op id or the op key; the next step repeats the command.
/// - IntentOpen: refused, naming the open intent's op id; nothing was pushed, and the owner is this repository's
///   backup.
///
/// Every refusal is exit 3, outcome "refused", with no fields.
pub fn backup_error_report(verb: &str, error: &BackupError, remote: &str) -> Report {
    match error {
        BackupError::Host(_) => failure_report(verb, "this machine's host name could not be read"),
        BackupError::BadHost(host) => {
            let (owner, next) = if verb == RESTORE {
                (
                    "the host named",
                    "name the host as its backup is named on the remote (refs/wuji-backup/<host>/): ccwuji \
                     restore-backup <host> --actor <name>",
                )
            } else {
                (
                    "this machine's host name",
                    "give this machine a host name that holds no '/', then repeat the same command",
                )
            };
            let line = format!("host {host:?} cannot name a backup namespace: it is empty or holds '/'");
            landing_refusal(verb, vec![line], owner, next.to_string())
        }
        BackupError::Git(_) => {
            failure_report(verb, &format!("git failed while reading the refs or talking to the remote {remote}"))
        }
        BackupError::Refused { refname, refusal } => landing_refusal(
            verb,
            vec![format!("the remote {remote} refused to move {refname}: {}", refusal_words(refusal))],
            &format!("the remote {remote}"),
            refusal_next(refusal, remote),
        ),
        BackupError::Oplog(OplogError::Lock(lock)) => {
            busy_lock_report(verb, lock, if verb == BACKUP { MAY_HAVE_RUN } else { FETCHED })
        }
        BackupError::Oplog(error) => oplog_failure_report(verb, error),
        BackupError::OpFailed(record) => landing_refusal(
            verb,
            vec![format!("op {} moved nothing: a local ref was not at its expected value", record.op_id)],
            "the local refs",
            "repeat the same command; it reads the refs afresh".to_string(),
        ),
        BackupError::OpRepeated(record) => landing_refusal(
            verb,
            vec![format!("op key {} is already done in the op log, so nothing moved", record.key)],
            "the op log",
            "repeat the same command".to_string(),
        ),
        BackupError::IntentOpen(record) => landing_refusal(
            verb,
            vec![format!(
                "op {} is an open land-backup intent with this run's key, so nothing was pushed",
                record.op_id
            )],
            "this repository's backup",
            "ccwuji backup".to_string(),
        ),
    }
}

/// Why the remote refused, in the cli's words; an unclassified refusal quotes git's summary.
fn refusal_words(refusal: &PushRefusal) -> String {
    match refusal {
        PushRefusal::StaleLease => "it moved on the remote since it was listed".to_string(),
        PushRefusal::NonFastForward => "the move is not a fast-forward".to_string(),
        PushRefusal::Hook => "a hook on the remote declined it".to_string(),
        PushRefusal::Other(summary) => format!("git's summary was {summary}"),
    }
}

/// A stale lease is listed afresh by a repeat; any other refusal stands until it is cleared on the remote.
fn refusal_next(refusal: &PushRefusal, remote: &str) -> String {
    match refusal {
        PushRefusal::StaleLease => "repeat the same command; it lists the backup afresh".to_string(),
        PushRefusal::NonFastForward | PushRefusal::Hook | PushRefusal::Other(_) => {
            format!("clear what the remote {remote} refuses for refs/wuji-backup/, then repeat the same command")
        }
    }
}
