use wuji_types::Oid;

use super::IdSource;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedRole {
    pub role: String,
    pub id: Oid,
    pub source: IdSource,
}
