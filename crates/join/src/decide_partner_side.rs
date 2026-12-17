//! decide_partner_side: whether a request partner is read as its zone's tip, and why. decide_partner_side_tests
//! covers each rule.

use oplog::WujiTrailers;

/// Why a request partner's side is its zone's tip, or None when it is the branch tip. The rules, in this order: no
/// branch, or a branch tip the partner's zone holds (`zone_holds_branch`) -> `joined or gone`; with `joining` Some
/// (zone, request), one of `side_trailers` (the trailers of the commits the branch holds and the joining zone's tip
/// does not) carrying that request's Wuji-Request and Wuji-Zone -> `holds this request's own work`; else, one of
/// those commits unreadable (`unreadable`: its trailers cannot be read) -> `holds a commit whose trailers cannot be
/// read`. With `joining` None (the cut, whose new request has no commits of its own) only a missing branch falls back.
pub(crate) fn decide_partner_side(
    branch: bool,
    zone_holds_branch: bool,
    side_trailers: &[WujiTrailers],
    unreadable: bool,
    joining: Option<(&str, &str)>,
) -> Option<&'static str> {
    if !branch || (joining.is_some() && zone_holds_branch) {
        return Some("joined or gone");
    }
    let (zone, request) = joining?;
    if side_trailers
        .iter()
        .any(|trailers| trailers.request.as_deref() == Some(request) && trailers.zone.as_deref() == Some(zone))
    {
        return Some("holds this request's own work");
    }
    unreadable.then_some("holds a commit whose trailers cannot be read")
}
