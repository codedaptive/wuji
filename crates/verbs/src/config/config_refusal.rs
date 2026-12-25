use std::path::Path;

use crate::report::{ExitCode, Report};

use super::ConfigError;

pub fn config_refusal(verb: &str, error: &ConfigError, path: &Path) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Usage,
        outcome: "bad-config".to_string(),
        lines: vec![error.reason.clone(), "nothing changed".to_string()],
        owner: Some("whoever sets up Wuji in this repository".to_string()),
        next: format!("fix or remove {}, then repeat the same command", path.display()),
        fields: Vec::new(),
    }
}
