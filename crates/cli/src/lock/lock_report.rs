//! The report of a verb whose lock could not be taken (busy is exit 4).
//! Shell API: locked_act_waiting, locked_pair_act, locked_zones_act, oplog_report, scoped_lock_report,
//! absorb_join_refusal, join_refusal_report, evidence_error_report, folder_error_report, folders_error_report,
//! need_error_report, oplog_failure_report, restore_error_report, save_error_report, snapshot_error_report and
//! busy_lock_report call it.

use oplog::{LockError, LockRecord};

use crate::report::{failure_report, ExitCode, OutValue, Report};

const LATER: &str = "repeat the same command later";

/// Held and TakeoverInProgress: busy, naming the file and its holder's pid, host, op key and since (unix
/// seconds), owner "pid <pid> on <host>", with the holder as --json fields. Contended: busy, no holder. On those three,
/// each takeover guard the acquire removed (`removed_guards`, in order) follows as a line of its own naming its pid,
/// host, op key and since; none removed adds no line. BadName: refused, the zone cannot name a lock file. Every other
/// lock error: failure with the error's text, which names the removed guards itself.
pub fn lock_report(verb: &str, error: &LockError) -> Report {
    match error {
        LockError::Held { path, holder, removed_guards } => busy_by(
            verb,
            format!("the lock {} is held by {}", path.display(), holder_text(holder)),
            holder,
            removed_guards,
        ),
        LockError::TakeoverInProgress { path, holder, removed_guards } => busy_by(
            verb,
            format!("a takeover of the lock is in progress: {} is held by {}", path.display(), holder_text(holder)),
            holder,
            removed_guards,
        ),
        LockError::Contended { path, removed_guards } => Report {
            verb: verb.to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: with_guard_lines(
                format!("the lock {} kept changing hands; nothing ran", path.display()),
                removed_guards,
            ),
            owner: None,
            next: LATER.to_string(),
            fields: Vec::new(),
        },
        LockError::BadName(zone) => Report {
            verb: verb.to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![format!("the zone {zone:?} cannot name a lock file; nothing ran")],
            owner: Some("the zones in the Wuji config".to_string()),
            next: "name zones with letters, digits, '-', '_' and '.', not starting with '.'".to_string(),
            fields: Vec::new(),
        },
        other => failure_report(verb, &other.to_string()),
    }
}

fn holder_text(holder: &LockRecord) -> String {
    format!(
        "pid {} on {} for op {} since {} (unix seconds); nothing ran",
        holder.pid, holder.host, holder.key, holder.since
    )
}

/// `line`, then one line per removed takeover guard, in order.
fn with_guard_lines(line: String, removed_guards: &[LockRecord]) -> Vec<String> {
    std::iter::once(line)
        .chain(removed_guards.iter().map(|guard| {
            format!(
                "removed the dead takeover guard of pid {} on {} for op {} since {} (unix seconds)",
                guard.pid, guard.host, guard.key, guard.since
            )
        }))
        .collect()
}

fn busy_by(verb: &str, line: String, holder: &LockRecord, removed_guards: &[LockRecord]) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Busy,
        outcome: "busy".to_string(),
        lines: with_guard_lines(line, removed_guards),
        owner: Some(format!("pid {} on {}", holder.pid, holder.host)),
        next: LATER.to_string(),
        fields: vec![
            ("holder_pid".to_string(), OutValue::Number(u64::from(holder.pid))),
            ("holder_host".to_string(), OutValue::Text(holder.host.clone())),
            ("holder_key".to_string(), OutValue::Text(holder.key.clone())),
            ("since".to_string(), OutValue::Number(holder.since)),
        ],
    }
}
