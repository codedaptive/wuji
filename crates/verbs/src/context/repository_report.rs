use super::{context_report, ContextError};
use crate::report::Report;

pub fn repository_report(verb: &str, error: &ContextError) -> Report {
    match error {
        ContextError::NotARepository { .. } => Report {
            owner: Some("whoever sets up Wuji in this repository".to_string()),
            ..context_report(verb, error)
        },
        other => context_report(verb, other),
    }
}
