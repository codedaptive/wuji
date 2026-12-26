use std::path::PathBuf;
use std::time::Duration;

use ::join::{make_partner_merge_settling, cut_partner_side};
use folders::{make_request_folder_on_waiting, FolderSetup};
use gitio::Git;
use wuji_api::GitRefs;
use wuji_types::{
    zone_branch, AsZone, FolderError, FolderRecord, JoinError, JoinRunError, Partner, PartnerMerge, Settled,
};

use super::{own_folder_error_report, partner_conflict_report};
use verbs::folder::folder_error_report;
use verbs::config::{with_receipts, Config};
use crate::lock::folder_wait;
use verbs::report::{commit_signing_report, failure_report, Report};
use verbs::request_base::recorded_base_of;

const VERB: &str = "folder";

#[allow(clippy::too_many_arguments)]
pub(crate) fn cut_on_partners<L: wuji_api::LogOps>(
    setup: &FolderSetup<'_, Git>,
    log: &L,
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
        let expanded = partner.pin.as_deref().map(|pin| Git::rev_parse(setup.git, pin)).transpose()
            .map_err(|error| refused(FolderError::Git(error)))?;
        let side = match expanded {
            Some(None) => None,
            full => cut_partner_side(setup.git, name, full.flatten().as_ref().map(|oid| oid.as_str()))
                .map_err(|error| match error {
                    JoinRunError::ZoneMissing(_) => {
                        refused(FolderError::ZoneBranchMissing { branch: format!("zone/{}", name.zone) })
                    }
                    JoinRunError::Git(error) => refused(FolderError::Git(error)),
                    other => failure_report(VERB, &format!("ccwuji folder request: {other}")),
                })?,
        };
        let Some(side) = side else {
            let pin = partner.pin.as_deref().unwrap_or_default();
            return Err(Report {
                verb: VERB.into(),
                exit: verbs::report::ExitCode::Refused,
                outcome: "refused".into(),
                lines: vec![format!("{}@{pin} is not a commit on zone {} or one of its request branches", name.zone, name.zone),
                    "nothing was made".into()],
                owner: Some(format!("the coordinator of zone {}", name.zone)),
                next: "repeat with a commit reachable from the partner zone or one of its requests".into(),
                fields: vec![("partner".into(), verbs::report::OutValue::Text(name.zone.clone()))],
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
            let made = make_request_folder_on_waiting(setup, log, zone, request, paths, &base, folder_wait(folders_wait));
            let record = made.map_err(|error| own_folder_error_report("request", &error, &setup.path))?;
            Ok((record, as_zone, settled))
        }
    }
}
