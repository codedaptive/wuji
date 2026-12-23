use wuji_types::WujiTrailers;

pub(crate) fn decide_partner_side(
    branch: bool,
    zone_holds_branch: bool,
    side_trailers: &[WujiTrailers],
    unreadable: bool,
    joining: (&str, &str),
) -> Option<&'static str> {
    if !branch || zone_holds_branch {
        return Some("joined or gone");
    }
    let (zone, request) = joining;
    if side_trailers
        .iter()
        .any(|trailers| trailers.request.as_deref() == Some(request) && trailers.zone.as_deref() == Some(zone))
    {
        return Some("holds this request's own work");
    }
    unreadable.then_some("holds a commit whose trailers cannot be read")
}
