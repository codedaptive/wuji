use crate::left_partner::LeftPartner;
use crate::request_base::RequestBase;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedBase {
    pub base: RequestBase,
    pub left_partners: Vec<LeftPartner>,
}
