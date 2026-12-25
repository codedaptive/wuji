use wuji_api::GitRefs;
use crate::{PartnerName, PartnerSide};
use wuji_types::JoinRunError;

pub(crate) fn unpinned<G: ?Sized + GitRefs>(git: &G, name: &PartnerName) -> Result<PartnerSide, JoinRunError> {
    let zone_ref = format!("refs/heads/zone/{}", name.zone);
    let zone = git
        .read_ref(&zone_ref)
        .map_err(JoinRunError::Git)?
        .ok_or(JoinRunError::ZoneMissing(zone_ref))?;
    let Some(request) = &name.request else {
        return Ok(PartnerSide {
            tip: zone,
            as_zone: None,
        });
    };
    let branch = format!("refs/heads/req/{}/{request}", name.zone);
    Ok(match git.read_ref(&branch).map_err(JoinRunError::Git)? {
        Some(tip) => PartnerSide { tip, as_zone: None },
        None => PartnerSide {
            tip: zone,
            as_zone: Some("joined or gone".into()),
        },
    })
}
