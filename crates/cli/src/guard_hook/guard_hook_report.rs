//! guard_hook_report: the report of the guard's verdict on one hook run.

use wuji_types::GuardVerdict;

use verbs::report::{ExitCode, Report};

/// Allow is exit Done, outcome "allowed", with no lines, owner or next: the binary prints nothing for it
/// (prints_nothing) and exits 0, which lets git go on, unless a chained hook ran: then it exits with that hook's code
/// (main_entry, CHAINED_EXIT). Refuse is exit Refused, outcome "refused", with the
/// verdict's why as the line, its owner and its next; the non-zero exit makes git abort the transaction or the push.
pub fn guard_hook_report(verdict: &GuardVerdict) -> Report {
    let (exit, outcome, lines, owner, next) = match verdict {
        GuardVerdict::Allow => (ExitCode::Done, "allowed", Vec::new(), None, String::new()),
        GuardVerdict::Refuse { why, owner, next } => {
            (ExitCode::Refused, "refused", vec![why.clone()], Some(owner.clone()), next.clone())
        }
    };
    Report { verb: "guard-hook".into(), exit, outcome: outcome.into(), lines, owner, next, fields: Vec::new() }
}
