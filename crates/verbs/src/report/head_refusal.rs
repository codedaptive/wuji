use super::{ExitCode, Report};

pub fn head_refusal(verb: &str, lines: Vec<String>, next: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: Some("the folder's HEAD".to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}
