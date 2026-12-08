//! join_on_base: joins a request made on a partner merge to its zone, merging with the record's own partners. It
//! takes no lock: the caller holds join-<zone> and has run recover.
//! No unit test: it only chooses join_recording or join_on_base_with, whose own headers name what covers them.
//! tests/partner_base covers it in a throwaway repository: an unchanged base joins the request's own commits to the
//! zone by one op and a repeat answers Plain(Joined); a moved partner rebases the request onto a new partner merge,
//! or is refused as PartnersConflicted with nothing moved; a replay conflict pauses keeping the new base, which
//! resolve_on_base hands back; a replay conflict onto the unchanged zone pauses keeping the zone tip with no
//! partners, which resolve_on_base hands back; no partners answers join's own answer. tests/partner_base's
//! recorded_base.rs covers the base before and after each op records, plain, remerged and onto the unchanged zone;
//! racing_zone_move.rs a zone moved sideways since it was read, refused as Protected with nothing logged.

use crate::join_recording::join_recording;
use crate::{join_on_base_with, BaseJoinAnswer, JoinRunError, PartnerName, RequestBase};
use gitio::Git;
use std::path::Path;

/// Joins `request_ref` (a full ref name), made on `base`, to zone `zone` (ref `refs/heads/zone/<zone>`). With no
/// partners it is join recording `base` as the base before (join_recording), its answer Plain. Otherwise it is
/// join_on_base_with over the record's own partners, named by zone and request in the record's order, and answers
/// its answer: each partner's side is read by partner_side (a zone partner's side its zone's tip, a request
/// partner's its branch tip unless that is joined or gone, or holds this request's own work, when it is its zone's
/// tip), and a side that is not the tip recorded for that partner is a moved partner, remerged.
pub fn join_on_base(
    git: &Git,
    folder: &Path,
    zone: &str,
    request_ref: &str,
    base: &RequestBase,
    actor: &str,
) -> Result<BaseJoinAnswer, JoinRunError> {
    if base.partners.is_empty() {
        return join_recording(git, folder, zone, request_ref, actor, Some(base)).map(BaseJoinAnswer::Plain);
    }
    let names: Vec<PartnerName> = base
        .partners
        .iter()
        .map(|partner| PartnerName { zone: partner.zone.clone(), request: partner.request.clone() })
        .collect();
    join_on_base_with(git, folder, zone, request_ref, base, &names, actor).map(|with| with.answer)
}
