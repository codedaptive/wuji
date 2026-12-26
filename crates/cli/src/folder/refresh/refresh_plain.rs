use wuji_system::System;
use folders::{set_zone_merge, set_zone_paths_waiting};
use verbs::config::Config;
use verbs::report::Report;
use verbs::zone_folder_move::{move_zone_folder, zone_values, ZoneFolderOutcome};

use crate::folder::{
    RefreshFacts, merge_refresh_report, own_folder_error_report, own_folder_gone, refresh_report, zone_move_folder_gone,
    zone_paths_line,
};
use verbs::folder::folder_error_report;
use crate::lock::folder_wait;

pub(crate) fn refresh_plain<L: wuji_api::LogOps>(
    facts: &RefreshFacts,
    log: &L,
    config: &Config,
    paths: &[String],
    with: &[String],
) -> Result<Report, Report> {
    let (git, folder, record) = (facts.git, facts.folder, facts.record);
    let zone = record.zone.as_str();
    let set = set_zone_paths_waiting(git, log, &System, folder, paths, Some(&facts.tip), folder_wait(facts.folders_wait))
        .map_err(|error| own_folder_error_report("refresh", &error, folder))?;
    let paths_changed = (&set.work_order_paths, &set.needed_paths) != (&record.work_order_paths, &record.needed_paths);
    let mut values = zone_values(&facts.records, &format!("refs/heads/zone/{zone}"), &facts.tip);
    values.extend(facts.merge.iter().map(|merge| merge.base.clone()));
    let outcome = move_zone_folder(git, config, folder, &values, &facts.tip);
    let earlier = paths_changed.then(|| zone_paths_line(zone, folder, paths, true)).into_iter().collect();
    if let Some(gone) = zone_move_folder_gone(git, folder, &outcome, earlier) {
        return Err(gone);
    }
    let report = refresh_report(zone, folder, &facts.tip, paths, paths_changed, &outcome, with);
    let at_tip = matches!(outcome, ZoneFolderOutcome::AtTip { .. } | ZoneFolderOutcome::Moved { .. });
    let back_from = facts.merge.as_ref().filter(|_| at_tip).map(|merge| &merge.base);
    if back_from.is_some() {
        set_zone_merge(git, &System, folder, None).map_err(|error| {
            own_folder_gone("folder", &error, folder, report.lines.clone())
                .unwrap_or_else(|| folder_error_report("refresh", &error))
        })?;
    }
    Ok(merge_refresh_report(report, zone, &facts.tip, None, &[], back_from))
}
