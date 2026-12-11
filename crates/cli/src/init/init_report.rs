//! The report of `ccwuji init`.

use std::path::Path;

use land::SharedHooksPath;

use super::InitDecision;
use crate::guard::scope_word;
use crate::report::{ExitCode, OutValue, Report};

/// The step after init: making a zone's folder.
const NEXT_DONE: &str = "ccwuji folder zone <zone> <path>";

/// The line and the step after init when the config holds no evidence rule (SPEC-land 10 "The rule").
const NO_RULE: &str = "no evidence rule is set: land and publish refuse until one is";
const NEXT_NO_RULE: &str = "ccwuji init --require-land <name> --require-publish <name> --replace, or --require-none";

/// Write and Replace: done, "written" or "replaced", naming the path and for Replace the keys changed.
/// AlreadyDone: done, "already-done", nothing changed. On these three, `rule_set` false (the config init wrote or
/// found holds no evidence rule) adds the line NO_RULE and makes next NEXT_NO_RULE; true leaves next NEXT_DONE.
/// `shared` (a core.hooksPath set in the system or global config, which `ccwuji guard install` refuses) adds, as
/// their last line, that it is shared with other repositories and `ccwuji guard status` says what to do; next stays.
/// Refused: exit 3, naming the keys that differ, owned by the existing config, whatever `rule_set` and `shared` are.
/// Every arm carries the path as the --json field config_path, then shared_hooks: `shared`'s hooks_path, scope and
/// origin as an object, or null.
pub fn init_report(decision: &InitDecision, path: &Path, rule_set: bool, shared: Option<&SharedHooksPath>) -> Report {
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
    let next = match (exit, rule_set) {
        (ExitCode::Done, false) => {
            lines.push(NO_RULE.to_string());
            NEXT_NO_RULE
        }
        _ => next,
    };
    if let (ExitCode::Done, Some(shared)) = (exit, shared) {
        lines.push(format!(
            "core.hooksPath is set in the {} git config ({}), shared with other repositories: ccwuji guard install \
             will refuse it; ccwuji guard status says how to give this repository its own",
            scope_word(shared.scope),
            shared.origin.display()
        ));
    }
    let shared_hooks = shared.map_or(OutValue::Null, |shared| {
        OutValue::Object(vec![
            ("hooks_path".to_string(), OutValue::Text(shared.value.display().to_string())),
            ("scope".to_string(), OutValue::Text(scope_word(shared.scope).to_string())),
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
