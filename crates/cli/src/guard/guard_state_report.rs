//! The report of `ccwuji guard status`: the guard as guard_status found it, against the branches the config names.

use std::path::{Path, PathBuf};

use land::{GuardState, HookState, HooksPathError, LandRefs, SharedHooksPath};

use super::{
    foreign_hook_report, guard_fields, guard_in_place, guard_installed_report, hooks_path_report, shared_status_report,
};
use crate::report::{ExitCode, OutValue, Report};

/// The hooks the guard installs, in the order land reads and refuses them.
const HOOKS: [&str; 2] = ["reference-transaction", "pre-push"];

/// Fields in every case: guard_fields(state), then `shared` (the Shared fields of hooks_path_report over
/// `state.shared` and `common`, as an object: hooks_path, scope, origin, folder, own_folder; null when not shared)
/// and `relative` (`state.relative`'s value, null when none). With `state.relative`, hooks_path_report's two Relative
/// lines follow the case's own lines; its exit, outcome, owner and next stay.
/// - Any hook Foreign: exit 3 Refused, outcome "foreign-hook", foreign_hook_report's lines (one per foreign hook,
///   naming `<hooks_dir>/<name>`), owner "the repository's own hooks", next moving the repository's own hooks to
///   their own folder, then `ccwuji guard install --actor <name> --chain <that folder>`.
/// - Else with `state.shared`: shared_status_report's exit 0 Done, outcome "shared-hooks-folder".
/// - Else in place (guard_in_place against `refs`): guard_installed_report's exit 0 Done, outcome "installed", lines
///   (installed in hooks_dir, guarding refs/heads/<integration> and refs/heads/<origin> and pushes to <remote>), no
///   owner, next "nothing to do: git now refuses moves of <integration> and <origin> that Wuji did not make".
/// - Else exit 0 Done, outcome "not-installed", no owner. Lines: not installed in hooks_dir as the config asks, then
///   each missing hook by name, a missing guard.json, or a guard.json naming other branches or remote than `refs`
///   (both named). Next: `ccwuji guard install --actor <name>`.
pub fn guard_state_report(state: &GuardState, refs: &LandRefs, common: &Path) -> Report {
    let mut report = case_report(state, refs, common);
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

/// The case `state` falls in, before the relative lines and the shared and relative fields.
fn case_report(state: &GuardState, refs: &LandRefs, common: &Path) -> Report {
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
    if guard_in_place(state, refs) {
        return guard_installed_report(false, state);
    }
    let hooks_dir = state.hooks_dir.display();
    let mut lines = vec![format!("the guard is not installed in {hooks_dir} as the Wuji config asks")];
    for (name, _) in HOOKS.iter().zip(found).filter(|(_, hook)| *hook == HookState::Missing) {
        lines.push(format!("the {name} hook is missing from {hooks_dir}"));
    }
    match &state.refs {
        None => lines.push("there is no guard.json, so the guard has no branches to check".to_string()),
        Some(written) if written != refs => lines.push(format!(
            "guard.json guards {} and pushes to {}, but the Wuji config names {} and pushes to {}",
            branches(written),
            written.remote,
            branches(refs),
            refs.remote
        )),
        Some(_) => {}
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

/// "refs/heads/<integration> and refs/heads/<origin>".
fn branches(refs: &LandRefs) -> String {
    format!("refs/heads/{} and refs/heads/{}", refs.integration_branch, refs.origin_branch)
}
