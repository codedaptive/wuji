use crate::LeftPartner;
use crate::RequestBase;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedBase {
    pub base: RequestBase,
    pub left_partners: Vec<LeftPartner>,
}
