//! read_base_status: a request folder's recorded base and partners, and which partners moved since.
//! No unit test: it runs git and reads the folder record; partner_moved_tests covers the decision and
//! with_base_status_tests the report. The integration tests
//! crates/cli/tests/status_need_runs/status_partners_tests.rs cover it through `ccwuji status --json` in a request folder
//! cut with and without `--with`, before and after a partner zone moves.

use ::join::partner_side;
use folders::Folders;
use gitio::Git;
use verbs::context::{folder_record_of, FolderContext};
use verbs::request_base::read_request_base;
use wuji_api::GitRefs;
use wuji_system::System;
use wuji_types::{JoinRunError, Joining, Oid, PartnerName, PartnerSide, RecordedBase};

use super::{partner_moved, BaseStatus};
use crate::with_op_log;

/// read_request_base on the folder, each partner's side read as join reads it (join's partner_side: a zone
/// partner's zone tip, a request partner's branch tip or its zone's tip), then partner_moved. Only when a request
/// partner is in the set is this request read as joining onto its zone's tip, and so its own zone ref read; a set of
/// zone partners alone reads only those partners' zone refs. A partner whose zone ref is gone has no side. A record
/// that cannot be read or is missing is read_request_base's text; this request's zone ref missing (read only with a
/// request partner), or a git read that fails, is its error's text. A plain request reads no ref. Reads only: no
/// lock, no ref move.
pub fn read_base_status(git: &Git, folder: &FolderContext) -> Result<BaseStatus, String> {
    let RecordedBase { base, partners } = with_op_log(git, &folder.common, |log| {
        read_request_base(&Folders::new(git, log, &System), folder)
    })?;
    let joining = if partners.iter().any(|partner| partner.request.is_some()) {
        Some(joining(git, folder)?)
    } else {
        None
    };
    let current = partners
        .iter()
        .map(|partner| {
            let name = PartnerName { zone: partner.zone.clone(), request: partner.request.clone() };
            side_tip(partner_side(git, &name, joining.as_ref()))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let moved = partner_moved(&partners, &current);
    Ok(BaseStatus { base, partners, moved })
}

fn joining(git: &Git, folder: &FolderContext) -> Result<Joining, String> {
    let record = folder_record_of(folder).map_err(|error| error.to_string())?;
    let zone = record.zone.clone();
    let request = record.request.clone().ok_or("a request folder's record names no request")?;
    let zone_ref = format!("refs/heads/zone/{zone}");
    let zone_tip = git
        .read_ref(&zone_ref)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| JoinRunError::ZoneMissing(zone_ref).to_string())?;
    Ok(Joining { zone, request, zone_tip })
}

/// The side's tip; None when its zone ref is gone.
fn side_tip(side: Result<PartnerSide, JoinRunError>) -> Result<Option<Oid>, String> {
    match side {
        Ok(side) => Ok(Some(side.tip)),
        Err(JoinRunError::ZoneMissing(_)) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}
