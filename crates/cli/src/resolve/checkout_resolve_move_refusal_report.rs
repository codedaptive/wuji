use verbs::report::Report;
use wuji_types::{FolderError, Oid};

use super::resolve_move_refusal_report;
use crate::checkout_words;
use crate::join::checkout_move_refusal_report;

const ZONE_CHANGED: &str = "the folder could not move; edits on paths the zone changed stand in the way:";

pub(crate) fn checkout_resolve_move_refusal_report(
    error: &FolderError,
    parent: &str,
    (snapshot_ref, snapshot_commit): (&str, &Oid),
    before: Vec<String>,
    moved: Option<&str>,
) -> Report {
    if !matches!(error, FolderError::MoveRefused { .. }) {
        return checkout_move_refusal_report("resolve", error, before, moved);
    }
    let report = checkout_words(resolve_move_refusal_report(error, snapshot_ref, snapshot_commit, before, moved));
    let own_line = |line: String| {
        if line == ZONE_CHANGED {
            format!("the folder could not move; edits on paths {parent} changed stand in the way:")
        } else {
            line
        }
    };
    Report { lines: report.lines.into_iter().map(own_line).collect(), ..report }
}
