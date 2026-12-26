use ::join::partner_side;
use folders::Folders;
use gitio::Git;
use verbs::context::{folder_record_of, FolderContext};
use verbs::report::{failure_report, own_git_failure, Report};
use verbs::request_base::{base_read_report, read_request_base};
use wuji_api::GitRefs;
use wuji_system::System;
use wuji_types::{JoinError, JoinRunError, Joining, Oid, PartnerName, PartnerSide, RecordedBase};

use super::{partner_moved, BaseStatus};
use crate::with_op_log;

pub fn read_base_status(git: &Git, folder: &FolderContext, verb: &str) -> Result<BaseStatus, Report> {
    let RecordedBase { base, partners } = with_op_log(git, &folder.common, |log| {
        read_request_base(&Folders::new(git, log, &System), &System, folder)
    })
    .map_err(|error| base_read_report(verb, &folder.toplevel, Vec::new(), error))?;
    let joining = if partners.iter().any(|partner| partner.request.is_some()) {
        Some(joining(git, folder, verb)?)
    } else {
        None
    };
    let current = partners
        .iter()
        .map(|partner| {
            let name = PartnerName { zone: partner.zone.clone(), request: partner.request.clone() };
            side_tip(partner_side(git, &name, joining.as_ref()), folder, verb)
        })
        .collect::<Result<Vec<_>, Report>>()?;
    let moved = partner_moved(&partners, &current);
    Ok(BaseStatus { base, partners, moved })
}

fn joining(git: &Git, folder: &FolderContext, verb: &str) -> Result<Joining, Report> {
    let record = folder_record_of(folder).map_err(|error| failure_report(verb, &error.to_string()))?;
    let zone = record.zone.clone();
    let request = record
        .request
        .clone()
        .ok_or_else(|| failure_report(verb, "a request folder's record names no request"))?;
    let zone_ref = format!("refs/heads/zone/{zone}");
    let zone_tip = git
        .read_ref(&zone_ref)
        .map_err(|error| own_git_failure(verb, &error, Some(folder.toplevel.as_path()), &error.to_string()))?
        .ok_or_else(|| failure_report(verb, &JoinRunError::ZoneMissing(zone_ref).to_string()))?;
    Ok(Joining { zone, request, zone_tip })
}

fn side_tip(
    side: Result<PartnerSide, JoinRunError>,
    folder: &FolderContext,
    verb: &str,
) -> Result<Option<Oid>, Report> {
    let error = match side {
        Ok(side) => return Ok(Some(side.tip)),
        Err(JoinRunError::ZoneMissing(_)) => return Ok(None),
        Err(error) => error,
    };
    let what = error.to_string();
    Err(match &error {
        JoinRunError::Git(git) | JoinRunError::Replay(JoinError::Git(git)) => {
            own_git_failure(verb, git, Some(&folder.toplevel), &what)
        }
        _ => failure_report(verb, &what),
    })
}
