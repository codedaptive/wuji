//! refresh_plain: the plain `ccwuji folder refresh` under the join-<zone> lock: a zone folder set to its zone's own
//! paths and brought to its zone branch's tip, from a partner merge too when its record names one.
//! No sibling test: it runs git and folders on a real folder; refresh_report_tests and merge_refresh_report_tests
//! cover its reports. crates/cli/tests/folder_runs/run_folder_refresh_tests.rs and run_folder_refresh_with_tests.rs
//! cover it through the binary.

use folders::{set_zone_merge, set_zone_paths_waiting};
use oplog::KillPidProbe;

use super::{folder_error_report, merge_refresh_report, refresh_report, RefreshFacts};
use crate::config::Config;
use crate::report::Report;
use crate::zone_folder_move::{move_zone_folder, zone_values, ZoneFolderOutcome};

/// folders' set_zone_paths_waiting with `paths`, waiting up to `facts.folders_wait` for a held `folders` lock (its
/// refusal, busy past the bound included, is folder_error_report), the paths counting as changed when the record's
/// work-order or needed paths differ from `facts.record`'s; then move_zone_folder with `config` to the tip over
/// zone_values and, when the record names a merge, that merge's commit as one value more, so a folder on the merge
/// moves from the merge's tree to the tip's. Once the folder is at the tip (AtTip or Moved) the record's merge is
/// removed (set_zone_merge None; its refusal is folder_error_report). The record is written before the files move
/// onto a merge and removed only after they are back, so a kill at any point is finished by the repeat: an index at a
/// tree the zone branch held with the merge still recorded is brought to the tip and the merge removed.
/// The report is refresh_report's at the tip (`with` the partners its repeat names), with merge_refresh_report's
/// back-from line when a merge was removed.
pub(crate) fn refresh_plain(
    facts: &RefreshFacts,
    config: &Config,
    paths: &[String],
    with: &[String],
) -> Result<Report, Report> {
    let (git, folder, record) = (facts.git, facts.folder, facts.record);
    let zone = record.zone.as_str();
    let refused = |error| folder_error_report("refresh", &error);
    let set = set_zone_paths_waiting(git, folder, paths, &KillPidProbe, facts.folders_wait).map_err(refused)?;
    let paths_changed = (&set.work_order_paths, &set.needed_paths) != (&record.work_order_paths, &record.needed_paths);
    let mut values = zone_values(&facts.records, &format!("refs/heads/zone/{zone}"), &facts.tip);
    values.extend(facts.merge.iter().map(|merge| merge.base.clone()));
    let outcome = move_zone_folder(git, config, folder, &values, &facts.tip);
    let at_tip = matches!(outcome, ZoneFolderOutcome::AtTip { .. } | ZoneFolderOutcome::Moved { .. });
    let back_from = facts.merge.as_ref().filter(|_| at_tip).map(|merge| &merge.base);
    if back_from.is_some() {
        set_zone_merge(git, folder, None).map_err(refused)?;
    }
    let report = refresh_report(zone, folder, &facts.tip, paths, paths_changed, &outcome, with);
    Ok(merge_refresh_report(report, zone, &facts.tip, None, &[], back_from))
}
