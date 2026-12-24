use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SquashOfRead {
    NotPublishing,
    Missing,
    Found { commit: Oid, held: Option<Oid> },
    Superseded { commit: Oid },
}
