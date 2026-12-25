use std::path::Path;

use crate::report::{ExitCode, Report};

pub fn missing_config_report(verb: &str, path: &Path) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Usage,
        outcome: "no-config".to_string(),
        lines: vec![format!("there is no Wuji config at {}", path.display()), "nothing ran".to_string()],
        owner: Some("whoever sets up Wuji in this repository".to_string()),
        next: "ccwuji init".to_string(),
        fields: Vec::new(),
    }
}
