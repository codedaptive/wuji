use wuji_types::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZoneOld {
    AtTip,
    From(Oid),
    NoMatch,
}
