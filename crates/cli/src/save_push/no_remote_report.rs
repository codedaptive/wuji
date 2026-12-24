use super::{push_fields, PushFacts};
use crate::report::{ExitCode, Report};

pub fn no_remote_report(facts: &PushFacts) -> Report {
    Report {
        verb: "save-push".to_string(),
        exit: ExitCode::Usage,
        outcome: "no-remote".to_string(),
        lines: vec![
            "the Wuji config names no checkpoint_remote, so save-push has nowhere to push; nothing ran".to_string(),
        ],
        owner: Some("whoever set up Wuji in this repository".to_string()),
        next: "set it with ccwuji init and --checkpoint-remote <name>, then ccwuji save-push".to_string(),
        fields: push_fields(facts),
    }
}
