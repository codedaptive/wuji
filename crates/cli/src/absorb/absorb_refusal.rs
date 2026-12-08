//! absorb_refusal: absorb refused before anything is taken (SPEC-cli 02, "ccwuji absorb"). absorb_refusal_tests
//! covers it.

use crate::report::{ExitCode, Report};

/// Exit 3, outcome "refused", owner this request, nothing changed: a join `paused` in the folder, next `ccwuji
/// resolve`; else any of this request's `attempts` remaining (their branches and orphan attempt folders, named), next
/// `wait for the harness to keep or drop the attempts`. None when neither holds. A paused join is said first: resolve
/// settles it in this folder, while the attempts wait on the harness.
pub(crate) fn absorb_refusal(paused: bool, attempts: &[String]) -> Option<Report> {
    let (why, next) = if paused {
        ("a join is paused in this folder, so absorb rewrites nothing".to_string(), "ccwuji resolve")
    } else if !attempts.is_empty() {
        (
            format!("attempts of this request remain ({}), so absorb rewrites nothing", attempts.join(", ")),
            "wait for the harness to keep or drop the attempts",
        )
    } else {
        return None;
    };
    Some(Report {
        verb: "absorb".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![why, "nothing changed".to_string()],
        owner: Some("this request".to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    })
}
