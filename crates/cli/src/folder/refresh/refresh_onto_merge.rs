use wuji_system::System;
use ::join::make_partner_merge_settling;
use folders::{set_zone_merge, set_zone_paths_waiting};
use verbs::config::{with_receipts, Config};
use verbs::report::{commit_signing_report, failure_report, with_settled, ExitCode, Report};
use verbs::request_base::{partners_line, recorded_base_of};
use verbs::zone_folder_move::{move_zone_folder, zone_values};
use wuji_api::GitRefs;
use wuji_types::{zone_branch, FolderError, JoinError, Oid, Partner, PartnerMerge, Settled};

use crate::folder::{
    RefreshFacts, merge_refresh_report, own_folder_gone, refresh_conflict_report, refresh_plain, refresh_report,
    zone_move_folder_gone, zone_paths_line,
};
use verbs::folder::folder_error_report;
use crate::lock::folder_wait;

const VERB: &str = "folder";

pub(crate) fn refresh_onto_merge<L: wuji_api::LogOps>(
    facts: &RefreshFacts,
    log: &L,
    config: &Config,
    paths: &[String],
    merge_paths: &[String],
    partners: &[String],
) -> Result<Report, Report> {
    let (git, folder) = (facts.git, facts.folder);
    let zone = facts.record.zone.as_str();
    let refused = |error: FolderError, earlier: &[String]| {
        own_folder_gone(VERB, &error, folder, earlier.to_vec())
            .unwrap_or_else(|| folder_error_report("refresh", &error))
    };
    let tip_of = |name: &String| -> Result<Partner, FolderError> {
        let branch = zone_branch(name).map_err(FolderError::Plan)?;
        let tip: Option<Oid> = git.read_ref(&format!("refs/heads/{branch}")).map_err(FolderError::Git)?;
        Ok(Partner { zone: name.clone(), request: None, tip: tip.ok_or(FolderError::ZoneBranchMissing { branch })? })
    };
    let tips = partners.iter().map(tip_of).collect::<Result<Vec<_>, _>>().map_err(|error| refused(error, &[]))?;
    let (merge, settled) = match with_receipts(config, |receipts| {
        make_partner_merge_settling(git, &facts.tip, &tips, receipts)
    }) {
        Err(error) => {
            return Err(match &error {
                JoinError::Git(git) => commit_signing_report(VERB, git, None),
                _ => None,
            }
            .unwrap_or_else(|| failure_report(VERB, &format!("ccwuji folder refresh: {error}"))))
        }
        Ok(Settled { answer: PartnerMerge::Conflicted { zone: partner, files }, .. }) => {
            return Err(refresh_conflict_report(zone, folder, &partner, &files))
        }
        Ok(Settled { answer: PartnerMerge::Merged(base), settled }) => (recorded_base_of(&base), settled),
    };
    let in_zone: Vec<String> =
        partners.iter().filter(|name| !merge.partners.iter().any(|kept| &kept.zone == *name)).cloned().collect();
    if merge.partners.is_empty() {
        let report = refresh_plain(facts, log, config, paths, partners)?;
        let report = merge_refresh_report(report, zone, &facts.tip, None, &in_zone, None);
        return Ok(with_settled(report, &settled, "zone"));
    }
    let mut earlier = Vec::new();
    if facts.merge.as_ref().is_some_and(|recorded| recorded != &merge) {
        let back = refresh_plain(facts, log, config, paths, partners)?;
        if back.exit != ExitCode::Done {
            return Ok(back);
        }
        earlier = back.lines;
    }
    let set = set_zone_paths_waiting(git, log, &System, folder, merge_paths, Some(&merge.base), folder_wait(facts.folders_wait))
        .map_err(|error| refused(error, &earlier))?;
    let record = facts.record;
    let paths_changed = (&set.work_order_paths, &set.needed_paths) != (&record.work_order_paths, &record.needed_paths);
    if paths_changed {
        earlier.push(zone_paths_line(zone, folder, merge_paths, true));
    }
    set_zone_merge(git, &System, folder, Some(&merge)).map_err(|error| refused(error, &earlier))?;
    if facts.merge.as_ref() != Some(&merge) {
        earlier.push(partners_line(&merge.partners));
    }
    let values = zone_values(&facts.records, &format!("refs/heads/zone/{zone}"), &facts.tip);
    let outcome = move_zone_folder(git, config, folder, &values, &merge.base);
    if let Some(gone) = zone_move_folder_gone(git, folder, &outcome, earlier) {
        return Err(gone);
    }
    let report = refresh_report(zone, folder, &merge.base, merge_paths, paths_changed, &outcome, partners);
    let report = merge_refresh_report(report, zone, &facts.tip, Some(&merge), &in_zone, None);
    Ok(with_settled(report, &settled, "zone"))
}
