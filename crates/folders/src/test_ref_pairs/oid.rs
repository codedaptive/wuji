//! Hex to Oid.

use wuji_types::Oid;

pub(crate) fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}
