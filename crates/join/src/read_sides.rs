//! read_sides: reads the sides a join on a partner base merges with. No unit test: it only composes partner_side and
//! is_ancestor; decide_partner_side_tests covers the side decision. tests/partner_base's partner_side.rs covers it
//! through join_on_base_with_settling: a request partner holding the joining request's own work is merged as its zone's tip
//! and answered in as_zone.

use crate::{partner_side, AsZone, JoinRunError, Joining, Partner, PartnerName};
use gitio::{Git, Oid};

/// Each of `names`' side by partner_side for `joining` (None when the joining request is unknown), in order, as the
/// current partners; a side `zone_tip` (the joining zone's tip) already holds, an ancestor of it or equal, is
/// dropped, as make_partner_merge_settling drops one. Each request partner read as its zone's tip is answered as an
/// AsZone, dropped or not, in the order named.
pub(crate) fn read_sides(
    git: &Git,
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
