use verbs::report::{ExitCode, Holder, Report};

pub(crate) fn absorb_refusal(paused: bool, attempts: &[String], holder: Holder) -> Option<Report> {
    let (why, next) = if paused {
        ("a join is paused in this folder, so absorb rewrites nothing".to_string(), "ccwuji resolve")
    } else if !attempts.is_empty() {
        (
            format!("attempts of {} remain ({}), so absorb rewrites nothing", holder.owner(), attempts.join(", ")),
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
        owner: Some(holder.owner().to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    })
}
