use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum OwnSelection {
    Merge(Oid),
    Commits { all: Vec<Oid>, rewritable: Vec<Oid> },
}
