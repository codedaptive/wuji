use wuji_api::{GitRefs, GitObjects, GitHistory};
use crate::decide_partner_side::decide_partner_side;
use crate::{JoinRunError, Joining, PartnerName, PartnerSide};
use wuji_types::{pick_wuji_trailers, Oid, WujiTrailers};

pub fn partner_side<G: ?Sized + GitRefs + GitObjects + GitHistory>(git: &G, partner: &PartnerName, joining: Option<&Joining>) -> Result<PartnerSide, JoinRunError> {
    let Some(joining) = joining else {
        return crate::unpinned::unpinned(git, partner);
    };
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
    let (side_trailers, unreadable) = match &branch {
        Some(tip) if !holds => trailers_not_in(git, &joining.zone_tip, tip)?,
        _ => (Vec::new(), false),
    };
    let why = decide_partner_side(
        branch.is_some(),
        holds,
        &side_trailers,
        unreadable,
        (joining.zone.as_str(), joining.request.as_str()),
    );
    match (why, branch) {
        (None, Some(tip)) => Ok(PartnerSide { tip, as_zone: None }),
        (why, _) => Ok(PartnerSide { tip: zone_tip, as_zone: why.map(String::from) }),
    }
}

fn trailers_not_in<G: ?Sized + GitObjects + GitHistory>(git: &G, zone_tip: &Oid, tip: &Oid) -> Result<(Vec<WujiTrailers>, bool), JoinRunError> {
    let mut all = Vec::new();
    let mut unreadable = false;
    for commit in git.rev_list(zone_tip, tip).map_err(JoinRunError::Git)? {
        let message = git.commit_info(&commit).map_err(JoinRunError::Git)?.message;
        let pairs = git.trailers(&message).map_err(JoinRunError::Git)?;
        match pick_wuji_trailers(&pairs) {
            Ok(trailers) => all.push(trailers),
            Err(_) => unreadable = true,
        }
    }
    Ok((all, unreadable))
}
