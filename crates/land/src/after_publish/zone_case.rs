use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ZoneCase {
    Current,
    Advance,
    Replay { base: Oid },
    NoSquashOf,
    SquashOfNotInZone { squash_of: Oid },
}
