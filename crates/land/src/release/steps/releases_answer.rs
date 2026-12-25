use wuji_types::Oid;

use super::FoundLine;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleasesAnswer {
    pub policy_commit: Oid,
    pub lines: Vec<FoundLine>,
}
