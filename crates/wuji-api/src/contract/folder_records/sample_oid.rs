use wuji_types::Oid;

pub(crate) fn sample_oid(digit: &str) -> Oid {
    Oid::parse(&digit.repeat(40)).unwrap()
}
