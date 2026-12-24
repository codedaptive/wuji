use super::{push_fields, PushFacts};
use crate::report::{ExitCode, Report};

pub fn save_push_attempt_refusal(facts: &PushFacts) -> Report {
    Report {
        verb: "save-push".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec!["save-push puts a request's branch on the remote; this is an attempt folder; nothing ran".to_string()],
        owner: Some("this request".to_string()),
        next: "keep or drop the attempts, then ccwuji save-push in the request's folder".to_string(),
        fields: push_fields(facts),
    }
}
