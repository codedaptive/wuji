use wuji_types::Oid;

pub(crate) fn choose_held(source: &Oid, recorded: Option<(Oid, bool)>, source_held: Option<bool>) -> Option<Oid> {
    match (recorded, source_held) {
        (Some((recorded, true)), _) => Some(recorded),
        (_, Some(true)) => Some(source.clone()),
        _ => None,
    }
}
