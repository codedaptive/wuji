use crate::report::{ExitCode, Report};

pub fn key_not_set_report(verb: &str, key: &str, flag: &str, value_word: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Usage,
        outcome: "bad-config".to_string(),
        lines: vec![format!("{key} is not set in the Wuji config"), "nothing ran".to_string()],
        owner: Some("whoever sets up Wuji in this repository".to_string()),
        next: format!("ccwuji init {flag} <{value_word}> --replace"),
        fields: Vec::new(),
    }
}
