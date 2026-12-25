use wuji_types::{LockError, LockRecord};

use crate::report::{failure_report, ExitCode, OutValue, Report};

const LATER: &str = "repeat the same command later";

pub fn lock_report_ran(verb: &str, error: &LockError, ran: &str) -> Report {
    match error {
        LockError::Held { path, holder, removed_guards } => busy_by(
            verb,
            format!("the lock {} is held by {}", path.display(), holder_text(holder, ran)),
            holder,
            removed_guards,
        ),
        LockError::TakeoverInProgress { path, holder, removed_guards } => busy_by(
            verb,
            format!("a takeover of the lock is in progress: {} is held by {}", path.display(), holder_text(holder, ran)),
            holder,
            removed_guards,
        ),
        LockError::Contended { path, removed_guards } => Report {
            verb: verb.to_string(),
            exit: ExitCode::Busy,
            outcome: "busy".to_string(),
            lines: with_guard_lines(
                format!("the lock {} kept changing hands{ran}", path.display()),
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

fn holder_text(holder: &LockRecord, ran: &str) -> String {
    format!(
        "pid {} on {} for op {} since {} (unix seconds){ran}",
        holder.pid, holder.host, holder.key, holder.since
    )
}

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
