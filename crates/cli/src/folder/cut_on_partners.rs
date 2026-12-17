//! cut_on_partners: the request folder of `ccwuji folder request ... --with <zone>|<zone>/<request>|<zone>@<commit>...`, made on a
//! merge of the zone's tip with each partner's side, for run_folder_request.
//! No sibling test: it reads refs and merges with git through join and folders; partner_conflict_report_tests covers
//! its refusal. The integration test crates/cli/tests/folder_runs/partner_cut_tests.rs covers it through the binary:
//! the folder cut on the merge of zone and partner (partner_cut_and_repeat), a partner the zone already holds dropped
//! (partner_cut_reports_partner_already_in_zone), a conflicting merge refused with nothing made
//! (partner_cut_conflict_makes_nothing), an open request partner's saved work in the cut, recorded with its request
//! (adr47_cut_open_request_and_join_own_commits), and a gone request partner read as its zone's tip
//! (adr47_cut_gone_request_as_zone). crates/cli/tests/folder_runs/partner_receipts_tests.rs covers its settling: a
//! receipt path both partners change settled to the requesting zone and listed, in JSON and text.

use std::path::PathBuf;
use std::time::Duration;

use ::join::{
    make_partner_merge_settling, cut_partner_side, AsZone, JoinError, JoinRunError, Partner, PartnerMerge,
    Settled,
};
use folders::plan::zone_branch;
use folders::{make_request_folder_on_waiting, FolderError, FolderRecord, FolderSetup};

use super::{folder_error_report, partner_conflict_report};
use crate::config::{with_receipts, Config};
use crate::report::{commit_signing_report, failure_report, Report};
use crate::request_base::recorded_base_of;

const VERB: &str = "folder";

/// Reads refs/heads/zone/<zone> and each partner's side with join's cut_partner_side, in
/// order: a zone partner's zone tip, a pin, a request branch tip, or the zone tip when the request branch is gone,
/// which the answer names in AsZone. A missing zone branch is ZoneBranchMissing naming `zone/<name>`, as folders
/// names it. Merges them with join's make_partner_merge_settling with the config's receipts (with_receipts) and makes
/// the folder on the merge with make_request_folder_on_waiting, waiting up to `folders_wait` for a held `folders`
/// lock (then busy, exit 4), recording the partners the merge kept, each with its request (join drops a partner the
/// zone already holds). The answer carries the receipt paths the merge settled. A conflict is
/// partner_conflict_report's refusal and join's error failure_report, both before anything is made; a merge commit
/// that could not be signed is commit_signing_report's.
pub(crate) fn cut_on_partners(
    setup: &FolderSetup,
    config: &Config,
    zone: &str,
    request: &str,
    paths: &[String],
    partners: &[crate::args::CutPartner],
    folders_wait: Duration,
) -> Result<(FolderRecord, Vec<AsZone>, Vec<PathBuf>), Report> {
    let refused = |error: FolderError| folder_error_report("request", &error);
    let branch = zone_branch(zone).map_err(|error| refused(FolderError::Plan(error)))?;
    let zone_tip = setup
        .git
        .read_ref(&format!("refs/heads/{branch}"))
        .map_err(|error| refused(FolderError::Git(error)))?
        .ok_or_else(|| refused(FolderError::ZoneBranchMissing { branch }))?;
    let (mut sides, mut as_zone) = (Vec::new(), Vec::new());
    for partner in partners {
        let name = &partner.name;
        let side = cut_partner_side(setup.git, name, partner.pin.as_deref()).map_err(|error| match error {
            JoinRunError::ZoneMissing(_) => {
                refused(FolderError::ZoneBranchMissing { branch: format!("zone/{}", name.zone) })
            }
            JoinRunError::Git(error) => refused(FolderError::Git(error)),
            other => failure_report(VERB, &format!("ccwuji folder request: {other}")),
        })?;
        let Some(side) = side else {
            let pin = partner.pin.as_deref().unwrap_or_default();
            return Err(Report {
                verb: VERB.into(),
                exit: crate::report::ExitCode::Refused,
                outcome: "refused".into(),
                lines: vec![format!("{}@{pin} is not a commit on zone {} or one of its request branches", name.zone, name.zone),
                    "nothing was made".into()],
                owner: Some(format!("the coordinator of zone {}", name.zone)),
                next: "repeat with a commit reachable from the partner zone or one of its requests".into(),
                fields: vec![("partner".into(), crate::report::OutValue::Text(name.zone.clone()))],
            });
        };
        if let (Some(request), Some(why)) = (&name.request, side.as_zone) {
            as_zone.push(AsZone { zone: name.zone.clone(), request: request.clone(), why });
        }
        sides.push(Partner { zone: name.zone.clone(), request: name.request.clone(), tip: side.tip });
    }
    let merged = with_receipts(config, |receipts| make_partner_merge_settling(setup.git, &zone_tip, &sides, receipts));
    match merged {
        Err(error) => Err(match &error {
            JoinError::Git(git) => commit_signing_report(VERB, git, None),
            _ => None,
        }
        .unwrap_or_else(|| failure_report(VERB, &format!("ccwuji folder request: {error}")))),
        Ok(Settled { answer: PartnerMerge::Conflicted { zone: partner, files }, .. }) => {
            Err(partner_conflict_report(zone, &partner, &files))
        }
        Ok(Settled { answer: PartnerMerge::Merged(base), settled }) => {
            let base = recorded_base_of(&base);
            let made = make_request_folder_on_waiting(setup, zone, request, paths, &base, folders_wait);
            Ok((made.map_err(refused)?, as_zone, settled))
        }
    }
}
