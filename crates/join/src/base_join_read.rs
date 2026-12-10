//! BaseJoinRead: what join_on_base_with_settling reads before deciding. A declaration only; decide_base_join_tests
//! exercises it.

use crate::partner::Partner;
use gitio::Oid;

/// The zone ref's tip, whether the request tip is already in the zone, the request's recorded base, that base's
/// parents, the record's partners in its order, and the partners read now (each named partner's side, those the
/// zone already holds dropped) in the order named.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BaseJoinRead {
    pub(crate) zone_tip: Oid,
    pub(crate) request_in_zone: bool,
    pub(crate) base: Oid,
    pub(crate) base_parents: Vec<Oid>,
    pub(crate) recorded: Vec<Partner>,
    pub(crate) current: Vec<Partner>,
}
