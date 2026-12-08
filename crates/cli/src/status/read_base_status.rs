//! read_base_status: a request folder's recorded base and partners, and which partners moved since.
//! No unit test: it runs git and reads the folder record; partner_moved_tests covers the decision and
//! with_base_status_tests the report. The integration tests
//! crates/cli/tests/status_need_runs/status_partners_tests.rs cover it through `ccwuji status --json` in a request folder
//! cut with and without `--with`, before and after a partner zone moves.

use folders::RecordedBase;
use gitio::{Git, Oid};
use join::{partner_side, JoinRunError, Joining, PartnerName, PartnerSide};

use super::{partner_moved, BaseStatus};
use crate::context::FolderContext;
use crate::request_base::read_request_base;

/// read_request_base on the folder, each partner's side read as join reads it (join's partner_side, for this
/// request joining onto its zone's tip: a zone partner's zone tip, a request partner's branch tip or its zone's tip),
/// then partner_moved. A partner whose zone ref is gone has no side. A record that cannot be read or is missing is
/// read_request_base's text; this request's zone ref missing, or a git read that fails, is its error's text. A plain
/// request reads no ref. Reads only: no lock, no ref move.
pub fn read_base_status(git: &Git, folder: &FolderContext) -> Result<BaseStatus, String> {
    let RecordedBase { base, partners } = read_request_base(folder)?;
    let current = if partners.is_empty() {
        Vec::new()
    } else {
        let joining = joining(git, folder)?;
        partners
            .iter()
            .map(|partner| {
                let name = PartnerName { zone: partner.zone.clone(), request: partner.request.clone() };
                side_tip(partner_side(git, &name, Some(&joining)))
            })
            .collect::<Result<Vec<_>, String>>()?
    };
    let moved = partner_moved(&partners, &current);
    Ok(BaseStatus { base, partners, moved })
}

/// This request, joining onto its zone's current tip.
fn joining(git: &Git, folder: &FolderContext) -> Result<Joining, String> {
    let zone = folder.record.zone.clone();
    let request = folder.record.request.clone().ok_or("a request folder's record names no request")?;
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
