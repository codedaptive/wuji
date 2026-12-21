use gitio::Oid;

pub(crate) fn replay_start_past_origin(
    start: &Oid,
    origin_fork: Option<&Oid>,
    start_below_origin_fork: bool,
) -> Oid {
    match origin_fork {
        Some(fork) if start_below_origin_fork => fork.clone(),
        _ => start.clone(),
    }
}
