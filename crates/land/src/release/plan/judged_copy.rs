use wuji_types::Oid;

use super::CopyVerdict;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct JudgedCopy {
    pub role: String,
    pub branch: String,
    pub reference: Oid,
    pub found: Option<Oid>,
    pub verdict: CopyVerdict,
}
