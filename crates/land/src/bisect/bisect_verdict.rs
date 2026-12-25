use wuji_types::{BisectNotFound, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BisectVerdict {
    FirstFailing(Oid),
    NotFound(BisectNotFound),
}
