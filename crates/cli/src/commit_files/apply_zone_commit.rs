use std::path::{Path, PathBuf};

use verbs::report::Report;
use wuji_types::{ApplyOutcome, Oid, OplogError};

use super::{commit_files_report, moved_since_read_refusal, squash_zone_next, zone_commit_apply_report};

const VERB: &str = "commit-files";

pub(super) fn apply_zone_commit(
    applied: Result<ApplyOutcome, OplogError>,
    zone: &str,
    top: &Path,
    tip: &Oid,
    commit: &Oid,
    paths: &[PathBuf],
) -> (Result<Report, Report>, bool) {
    let zone_ref = format!("refs/heads/zone/{zone}");
    match applied {
        Ok(ApplyOutcome::Done(record) | ApplyOutcome::Repeated(record)) => {
            let moved = record.moves.iter().find(|one| one.refname == zone_ref).map_or(commit, |one| &one.new);
            (Ok(commit_files_report(&zone_ref, tip, Some(moved), paths, squash_zone_next(zone))), true)
        }
        Ok(ApplyOutcome::Failed(_)) => (Err(moved_since_read_refusal(zone, top, tip, paths)), false),
        Err(error) => (Err(zone_commit_apply_report(VERB, &zone_ref, commit, &error)), false),
    }
}
