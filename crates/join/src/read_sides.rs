use wuji_api::{GitRefs, GitObjects, GitHistory};
use crate::{partner_side, AsZone, Joining, Partner, PartnerName};
use wuji_types::{JoinRunError, Oid};

pub(crate) fn read_sides<G: ?Sized + GitRefs + GitObjects + GitHistory>(
    git: &G,
    names: &[PartnerName],
    zone_tip: &Oid,
    joining: Option<&Joining>,
) -> Result<(Vec<Partner>, Vec<AsZone>), JoinRunError> {
    let mut current = Vec::new();
    let mut as_zone = Vec::new();
    for name in names {
        let side = partner_side(git, name, joining)?;
        if let (Some(request), Some(why)) = (&name.request, side.as_zone) {
            as_zone.push(AsZone { zone: name.zone.clone(), request: request.clone(), why });
        }
        if !git.is_ancestor(&side.tip, zone_tip).map_err(JoinRunError::Git)? {
            current.push(Partner { zone: name.zone.clone(), request: name.request.clone(), tip: side.tip });
        }
    }
    Ok((current, as_zone))
}
