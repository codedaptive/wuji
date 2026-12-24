use wuji_types::Oid;

pub(crate) fn integration_follows(landing: bool, integration: &Oid, origin: &Oid) -> bool {
    !landing && integration == origin
}
