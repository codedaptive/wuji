//! partner_side: reads the side a partner is merged as. decide_partner_side_tests covers its decision.
//! No unit test: it only composes git calls (read_ref, is_ancestor, rev_list, commit_info, the trailers read).
//! tests/partner_base's partner_side.rs covers it in a throwaway repository: a request partner's branch tip; its
//! zone's tip when the branch is gone, when the zone holds its tip and when it holds the joining request's own work;
//! the branch tip at the cut even holding that work; a zone partner's zone tip.

use crate::decide_partner_side::decide_partner_side;
use crate::{JoinRunError, Joining, PartnerName, PartnerSide};
use gitio::{Git, Oid};
use oplog::{read_wuji_trailers, WujiTrailerError, WujiTrailers};

/// The side of `partner`. A zone partner's side is the tip of `refs/heads/zone/<zone>`. A request partner's side is
/// the tip of `refs/heads/req/<zone>/<request>` (never its snapshot ref), read once, unless decide_partner_side reads
/// it as its zone's tip instead, with why in `as_zone`. `joining` is the request being joined, whose own work the
/// side must not hold; None at the cut. A missing zone ref is ZoneMissing naming it; a git failure is Git.
pub fn partner_side(git: &Git, partner: &PartnerName, joining: Option<&Joining>) -> Result<PartnerSide, JoinRunError> {
    let zone_ref = format!("refs/heads/zone/{}", partner.zone);
    let zone_tip = git.read_ref(&zone_ref).map_err(JoinRunError::Git)?.ok_or(JoinRunError::ZoneMissing(zone_ref))?;
    let Some(request) = &partner.request else {
        return Ok(PartnerSide { tip: zone_tip, as_zone: None });
    };
    let branch_ref = format!("refs/heads/req/{}/{request}", partner.zone);
    let branch = git.read_ref(&branch_ref).map_err(JoinRunError::Git)?;
    let holds = match &branch {
        Some(tip) => git.is_ancestor(tip, &zone_tip).map_err(JoinRunError::Git)?,
        None => false,
    };
    let side_trailers = match (joining, &branch) {
        (Some(joining), Some(tip)) if !holds => trailers_not_in(git, &joining.zone_tip, tip)?,
        _ => Vec::new(),
    };
    let why = decide_partner_side(
        branch.is_some(),
        holds,
        &side_trailers,
        joining.map(|joining| (joining.zone.as_str(), joining.request.as_str())),
    );
    match (why, branch) {
        (None, Some(tip)) => Ok(PartnerSide { tip, as_zone: None }),
        (why, _) => Ok(PartnerSide { tip: zone_tip, as_zone: why.map(String::from) }),
    }
}

/// The Wuji trailers of each commit `tip` holds and `zone_tip` does not. A commit whose Change-Id trailer is
/// malformed has none of its trailers read (pick_wuji_trailers refuses the whole message), so it counts as carrying
/// no trailers: it is not taken for the joining request's own work.
fn trailers_not_in(git: &Git, zone_tip: &Oid, tip: &Oid) -> Result<Vec<WujiTrailers>, JoinRunError> {
    let mut all = Vec::new();
    for commit in git.rev_list(zone_tip, tip).map_err(JoinRunError::Git)? {
        let message = git.commit_info(&commit).map_err(JoinRunError::Git)?.message;
        match read_wuji_trailers(git, &message) {
            Ok(trailers) => all.push(trailers),
            Err(WujiTrailerError::ChangeId(_)) => {}
            Err(WujiTrailerError::Git(error)) => return Err(JoinRunError::Git(error)),
        }
    }
    Ok(all)
}
