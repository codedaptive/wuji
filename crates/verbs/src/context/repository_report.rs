use super::{context_report, ContextError};
use crate::report::Report;

pub fn repository_report(verb: &str, error: &ContextError) -> Report {
    match error {
        ContextError::NotARepository { dir, error: git } => Report {
            lines: vec![format!("{} is in no git repository", dir.display()), git.to_string()],
            owner: Some("whoever sets up Wuji in this repository".to_string()),
            next: format!("run ccwuji {verb} inside the git repository"),
            ..context_report(verb, error)
        },
        other => context_report(verb, other),
    }
}
