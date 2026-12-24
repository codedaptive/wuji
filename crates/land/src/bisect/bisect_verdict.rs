use wuji_types::Oid;

use super::BisectNotFound;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BisectVerdict {
    FirstFailing(Oid),
    NotFound(BisectNotFound),
}
