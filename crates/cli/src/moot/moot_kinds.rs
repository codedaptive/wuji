//! moot_kinds: the events an answer carries, the MOOT-aware mode's event decision (SPEC-cli 01, "The MOOT-aware
//! mode", "What it logs").

use std::path::Path;

use wuji_types::{OpPhase, OpRecord};

use super::{report_field, MootKind};
use crate::after_publish::paused_zone_line;
use crate::args::{find_verb, VerbKind};
use crate::report::{ExitCode, OutValue, Report};

/// Each kind that holds, once, in MootKind's order; empty for a routine answer. `recovered` is what the verb's
/// start-up recover closed. Conflict: a join or resolve at exit 1. Pause: an after-publish, or after-publish in
/// hotfix mode (`--move` alone, after a hotfix; the verb is still after-publish), whose `paused` member lists a zone this run paused (one without paused_zone_line among the lines, which after-publish writes only for a
/// zone it found already paused). Resolved: a resolve at exit 0 answering "joined", "rebased" or "moved".
/// Collision: an overlap answering "overlaps". Recovery: a recovered record closed Done or Failed. Undo: an undo
/// "undone", or a restore "restored" whose `moves` is not empty. Refusal: any exit 3, or an exit 2 of an agent verb.
pub fn moot_kinds(report: &Report, recovered: &[OpRecord]) -> Vec<MootKind> {
    let verb = report.verb.as_str();
    let outcome = report.outcome.as_str();
    [
        (MootKind::Conflict, matches!(verb, "join" | "resolve") && report.exit == ExitCode::Conflict),
        (MootKind::Pause, verb == "after-publish" && paused_this_run(report)),
        (
            MootKind::Resolved,
            verb == "resolve" && report.exit == ExitCode::Done && matches!(outcome, "joined" | "rebased" | "moved"),
        ),
        (MootKind::Collision, verb == "overlap" && outcome == "overlaps"),
        (MootKind::Recovery, recovered.iter().any(|record| matches!(record.phase, OpPhase::Done | OpPhase::Failed))),
        (MootKind::Undo, moved_a_ref(verb, outcome, report)),
        (MootKind::Refusal, refused(report)),
    ]
    .into_iter()
    .filter_map(|(kind, holds)| holds.then_some(kind))
    .collect()
}

/// Whether `paused` lists a {zone, folder} entry with no paused_zone_line for it among the report's lines.
fn paused_this_run(report: &Report) -> bool {
    let Some(OutValue::List(entries)) = report_field(report, "paused") else {
        return false;
    };
    entries.iter().any(|entry| match (member(entry, "zone"), member(entry, "folder")) {
        (Some(zone), Some(folder)) => !report.lines.contains(&paused_zone_line(zone, Path::new(folder))),
        _ => false,
    })
}

/// The text of an Object's member `name`.
fn member<'a>(entry: &'a OutValue, name: &str) -> Option<&'a str> {
    let OutValue::Object(members) = entry else {
        return None;
    };
    members.iter().find_map(|(key, value)| match value {
        OutValue::Text(text) if key == name => Some(text.as_str()),
        _ => None,
    })
}

fn moved_a_ref(verb: &str, outcome: &str, report: &Report) -> bool {
    match (verb, outcome) {
        ("undo", "undone") => true,
        ("restore", "restored") => {
            matches!(report_field(report, "moves"), Some(OutValue::Texts(moves)) if !moves.is_empty())
        }
        _ => false,
    }
}

fn refused(report: &Report) -> bool {
    match report.exit {
        ExitCode::Refused => true,
        ExitCode::Usage => find_verb(&report.verb).is_some_and(|spec| spec.kind == VerbKind::Agent),
        _ => false,
    }
}
