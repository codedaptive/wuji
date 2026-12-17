//! refresh_onto_merge: `ccwuji folder refresh <zone folder> --with <zone>...` under the join-<zone> lock: the zone
//! folder put on a merge of its zone's tip with each partner zone's tip, for one run of the zone's tests (SPEC-cli 05,
//! ADR 0047). HEAD stays on zone/<zone>: only the index and files move, so the zone branch never takes partner
//! content.
//! No sibling test: it reads refs and merges with git through join and folders; refresh_conflict_report_tests,
//! refresh_report_tests and merge_refresh_report_tests cover its decisions.
//! crates/cli/tests/folder_runs/run_folder_refresh_with_tests.rs covers it through the binary: the folder on the
//! merge with the partner's file, HEAD on zone/<zone>, the zone branch unmoved, the merge and its partners recorded,
//! commit-files refused there, and the plain refresh back. crates/cli/tests/folder_runs/partner_receipts_tests.rs
//! covers its settling: a receipt path both partners change settled to the requesting zone tip and listed, in JSON
//! and text.

use ::join::{make_partner_merge_settling, JoinError, Partner, PartnerMerge, Settled};
use folders::plan::zone_branch;
use folders::{set_zone_merge, set_zone_paths_waiting, FolderError};
use gitio::Oid;
use oplog::KillPidProbe;

use super::{
    folder_error_report, merge_refresh_report, refresh_conflict_report, refresh_plain, refresh_report, RefreshFacts,
};
use crate::config::{with_receipts, Config};
use crate::report::{commit_signing_report, failure_report, with_settled, ExitCode, Report};
use crate::request_base::recorded_base_of;
use crate::zone_folder_move::{move_zone_folder, zone_values};

const VERB: &str = "folder";

/// Each partner's zone branch read once, in the order given (a missing one is ZoneBranchMissing, folder_error_report),
/// and join's make_partner_merge_settling(`facts.tip`, those tips) with the config's receipts (with_receipts); its
/// error is commit_signing_report's for a merge commit that could not be signed, else failure_report, and a conflict
/// refresh_conflict_report, all before anything changes. Partners the merge
/// dropped as already in the zone are named (merge_refresh_report's in_zone); with none left this is refresh_plain
/// with the zone's own `paths`.
/// Else: a folder whose record names another merge is first brought back by refresh_plain (a report that is not Done is
/// the answer); the paths set to `merge_paths`, the zone's and each partner's (set_zone_paths_waiting, waiting up to
/// `facts.folders_wait` for a held `folders` lock); the merge recorded (set_zone_merge) before any file moves; then
/// move_zone_folder with the config from the zone value the index stands on to the merge, an index at the merge's tree
/// being AtTip. The report is refresh_report's at the merge with merge_refresh_report's partners and fields; on that
/// merge with those paths already it is "already-refreshed". Both that report and the one with none left carry the
/// receipt paths the merge settled (with_settled, onto "zone": the field `settled` and its line last).
pub(crate) fn refresh_onto_merge(
    facts: &RefreshFacts,
    config: &Config,
    paths: &[String],
    merge_paths: &[String],
    partners: &[String],
) -> Result<Report, Report> {
    let (git, folder) = (facts.git, facts.folder);
    let zone = facts.record.zone.as_str();
    let refused = |error: FolderError| folder_error_report("refresh", &error);
    let tip_of = |name: &String| -> Result<Partner, FolderError> {
        let branch = zone_branch(name).map_err(FolderError::Plan)?;
        let tip: Option<Oid> = git.read_ref(&format!("refs/heads/{branch}")).map_err(FolderError::Git)?;
        Ok(Partner { zone: name.clone(), request: None, tip: tip.ok_or(FolderError::ZoneBranchMissing { branch })? })
    };
    let tips = partners.iter().map(tip_of).collect::<Result<Vec<_>, _>>().map_err(refused)?;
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
        let report = refresh_plain(facts, config, paths, partners)?;
        let report = merge_refresh_report(report, zone, &facts.tip, None, &in_zone, None);
        return Ok(with_settled(report, &settled, "zone"));
    }
    if facts.merge.as_ref().is_some_and(|recorded| recorded != &merge) {
        let back = refresh_plain(facts, config, paths, partners)?;
        if back.exit != ExitCode::Done {
            return Ok(back);
        }
    }
    let set = set_zone_paths_waiting(git, folder, merge_paths, &KillPidProbe, facts.folders_wait).map_err(refused)?;
    let record = facts.record;
    let paths_changed = (&set.work_order_paths, &set.needed_paths) != (&record.work_order_paths, &record.needed_paths);
    set_zone_merge(git, folder, Some(&merge)).map_err(refused)?;
    let values = zone_values(&facts.records, &format!("refs/heads/zone/{zone}"), &facts.tip);
    let outcome = move_zone_folder(git, config, folder, &values, &merge.base);
    let report = refresh_report(zone, folder, &merge.base, merge_paths, paths_changed, &outcome, partners);
    let report = merge_refresh_report(report, zone, &facts.tip, Some(&merge), &in_zone, None);
    Ok(with_settled(report, &settled, "zone"))
}
