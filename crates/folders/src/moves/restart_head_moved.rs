use wuji_types::Oid;

pub(super) fn restart_head_moved(
    listed: (&Option<String>, &Option<Oid>),
    current: (&Option<String>, &Option<Oid>),
) -> bool {
    listed != current
}
