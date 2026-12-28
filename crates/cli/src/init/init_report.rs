use std::path::Path;

use wuji_types::SharedHooksPath;

use super::InitDecision;
use verbs::report::{ExitCode, OutValue, Report};

const NEXT_DONE: &str = "ccwuji folder zone <zone> <path>";

pub fn init_report(decision: &InitDecision, path: &Path, shared: Option<&SharedHooksPath>) -> Report {
    let shown = path.display();
    let (exit, outcome, mut lines, owner, next) = match decision {
        InitDecision::Write => (ExitCode::Done, "written", vec![format!("wrote the Wuji config {shown}")], None, NEXT_DONE),
        InitDecision::Replace { keys } => (
            ExitCode::Done,
            "replaced",
            vec![format!("replaced the Wuji config {shown}; changed: {}", keys.join(", "))],
            None,
            NEXT_DONE,
        ),
        InitDecision::AlreadyDone => (
            ExitCode::Done,
            "already-done",
            vec!["nothing changed".to_string(), format!("the Wuji config {shown} already holds these values")],
            None,
            NEXT_DONE,
        ),
        InitDecision::Refused { keys } => (
            ExitCode::Refused,
            "refused",
            vec![
                format!("the Wuji config {shown} holds other values for: {}", keys.join(", ")),
                "nothing changed".to_string(),
            ],
            Some(format!("the existing config at {shown}")),
            "ccwuji init with the same values, or add --replace",
        ),
    };
    if let (ExitCode::Done, Some(shared)) = (exit, shared) {
        lines.push(format!(
            "core.hooksPath is set in the {} git config ({}), shared with other repositories: ccwuji guard install \
             will refuse it; ccwuji guard status says how to give this repository its own",
            shared.scope.word(),
            shared.origin.display()
        ));
    }
    let shared_hooks = shared.map_or(OutValue::Null, |shared| {
        OutValue::Object(vec![
            ("hooks_path".to_string(), OutValue::Text(shared.value.display().to_string())),
            ("scope".to_string(), OutValue::Text(shared.scope.word().to_string())),
            ("origin".to_string(), OutValue::Text(shared.origin.display().to_string())),
        ])
    });
    Report {
        verb: "init".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines,
        owner,
        next: next.to_string(),
        fields: vec![
            ("config_path".to_string(), OutValue::Text(path.display().to_string())),
            ("shared_hooks".to_string(), shared_hooks),
        ],
    }
}
