use wuji_types::Oid;

pub(crate) fn replay_start_past_origin(
    start: &Oid,
    origin_fork: &Oid,
    start_below_origin_fork: bool,
) -> Oid {
    if start_below_origin_fork { origin_fork.clone() } else { start.clone() }
}
