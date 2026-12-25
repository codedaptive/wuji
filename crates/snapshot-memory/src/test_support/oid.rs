use wuji_types::Oid;

pub(crate) fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}
