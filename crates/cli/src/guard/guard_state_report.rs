use std::path::{Path, PathBuf};

use wuji_types::{GuardState, HookState, HooksPathError, LandRefs, SharedHooksPath};

use super::{
    foreign_hook_report, guard_fields, guard_in_place, guard_installed_report, hooks_path_report, shared_status_report,
};
use verbs::report::{ExitCode, OutValue, Report};

const HOOKS: [&str; 2] = ["reference-transaction", "pre-push"];

pub fn guard_state_report(state: &GuardState, refs: Option<&LandRefs>, common: &Path) -> Report {
    let mut report = case_report(state, refs, common);
    if !state.protected.is_empty() {
        report.lines.push(format!("protected branches: {}", state.protected.join(", ")));
    }
    if let Some(value) = &state.relative {
        report.lines.extend(hooks_path_report(&HooksPathError::Relative { value: value.clone() }, common).lines);
    }
    let shared = state.shared.clone().map_or(OutValue::Null, |SharedHooksPath { value, scope, origin, folder }| {
        OutValue::Object(hooks_path_report(&HooksPathError::Shared { value, scope, origin, folder }, common).fields)
    });
    let relative = state.relative.as_ref().map_or(OutValue::Null, |value| OutValue::Text(value.display().to_string()));
    report.fields.extend([("shared".to_string(), shared), ("relative".to_string(), relative)]);
    report
}

fn case_report(state: &GuardState, refs: Option<&LandRefs>, common: &Path) -> Report {
    let found = [state.reference_transaction, state.pre_push];
    let foreign: Vec<PathBuf> = HOOKS
        .iter()
        .zip(found)
        .filter(|(_, hook)| *hook == HookState::Foreign)
        .map(|(name, _)| state.hooks_dir.join(name))
        .collect();
    if !foreign.is_empty() {
        return Report { fields: guard_fields(state), ..foreign_hook_report(&foreign) };
    }
    if let Some(shared) = &state.shared {
        return shared_status_report(state, shared, common);
    }
    if in_place(state, refs) {
        return guard_installed_report(false, state);
    }
    let hooks_dir = state.hooks_dir.display();
    let mut lines = vec![format!("the guard is not installed in {hooks_dir} as the Wuji config asks")];
    for (name, _) in HOOKS.iter().zip(found).filter(|(_, hook)| *hook == HookState::Missing) {
        lines.push(format!("the {name} hook is missing from {hooks_dir}"));
    }
    match (&state.refs, refs) {
        (None, _) => lines.push("there is no guard.json, so the guard has no branches to check".to_string()),
        (Some(written), Some(refs)) if written != refs => lines.push(format!(
            "guard.json guards {} and pushes to {}, but the Wuji config names {} and pushes to {}",
            branches(written),
            written.remote,
            branches(refs),
            refs.remote
        )),
        _ => {}
    }
    Report {
        verb: "guard".to_string(),
        exit: ExitCode::Done,
        outcome: "not-installed".to_string(),
        lines,
        owner: None,
        next: "ccwuji guard install --actor <name>".to_string(),
        fields: guard_fields(state),
    }
}

fn in_place(state: &GuardState, refs: Option<&LandRefs>) -> bool {
    refs.or(state.refs.as_ref()).is_some_and(|refs| guard_in_place(state, refs))
}

fn branches(refs: &LandRefs) -> String {
    format!("refs/heads/{} and refs/heads/{}", refs.integration_branch, refs.origin_branch)
}
