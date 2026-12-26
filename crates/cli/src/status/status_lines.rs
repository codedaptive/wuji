//! status_lines: the plain lines of `ccwuji status`, in a fixed order.

use std::path::PathBuf;

use super::StatusState;
use crate::join::MoveCause;
use crate::save::cap_refused_line;

pub fn status_lines(state: &StatusState) -> Vec<String> {
    let mut lines = vec![format!("request {} in zone {}", state.request, state.zone)];
    let path_lines: Vec<String> = [("changed", &state.paths.changed), ("untracked", &state.paths.untracked)]
        .iter()
        .filter(|(_, list)| !list.is_empty())
        .map(|(kind, list)| format!("{kind}: {}", joined(list)))
        .collect();
    if path_lines.is_empty() {
        lines.push("no changed or untracked paths".to_string());
    }
    lines.extend(path_lines);
    if !state.left_out.is_empty() {
        lines.push(format!("left out of the snapshot by rule, never saved: {}", joined(&state.left_out)));
    }
    if !state.paths.conflicted.is_empty() {
        lines.push(format!("unmerged: {}", joined(&state.paths.conflicted)));
    }
    lines.push(
        match (state.saved, state.left_out.is_empty()) {
            (false, _) => "there is work not yet saved",
            (true, true) => "everything is saved",
            (true, false) => "everything else is saved",
        }
        .to_string(),
    );
    lines.extend(state.refused.iter().map(cap_refused_line));
    lines.push(format!(
        "the zone has {}commits this request has not taken in",
        if state.zone_moved { "" } else { "no " }
    ));
    if state.joined {
        lines.push("the request is joined to the zone".to_string());
    }
    lines.extend(state.paused.iter().map(|paused| {
        format!(
            "a join is paused at commit {} with conflicted files: {}",
            paused.commit.as_str(),
            joined(&paused.files)
        )
    }));
    lines.extend(state.stalled.iter().map(|stalled| {
        let (request_ref, new, old) = (&stalled.request_ref, stalled.new.as_str(), stalled.old.as_str());
        match stalled.cause {
            MoveCause::Rebase => {
                format!("a folder move is stalled: {request_ref} stands at {new}, the folder at {old}")
            }
            MoveCause::FastForward => format!(
                "a folder move is stalled: a join fast-forwarded {request_ref} to {new}, the folder at {old}"
            ),
            MoveCause::Undo => format!(
                "an undo's folder move is stalled: the undo put {request_ref} back at {new}, the folder at {old}"
            ),
            MoveCause::Absorb => format!(
                "an absorb's index move is stalled: {request_ref} stands at {new}, the folder's index at {old}"
            ),
            MoveCause::UndoAbsorb => format!(
                "an undo's index move is stalled: the undo put {request_ref} back at {new}, the folder's index at {old}"
            ),
            MoveCause::Keep { attempt } => format!(
                "folder keep {attempt}'s folder move is stalled: {request_ref} stands at {new}, the folder at {old}"
            ),
        }
    }));
    lines.extend(state.overlaps.iter().map(|(other, paths)| format!("overlaps with {other}: {}", joined(paths))));
    if !state.gaps.is_empty() {
        lines.push(format!("gaps (needed outside the work order): {}", state.gaps.join(", ")));
    }
    lines
}

/// The paths as shown, separated by ", ".
fn joined(paths: &[PathBuf]) -> String {
    paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>().join(", ")
}
