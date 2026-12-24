use crate::squash::{PriorSquash, SquashRequest};
use wuji_types::Oid;

pub(crate) struct SquashInputs<'a> {
    pub(crate) tree: Oid,
    pub(crate) origin: &'a Oid,
    pub(crate) zone: &'a str,
    pub(crate) refname: String,
    pub(crate) prior: Option<PriorSquash>,
    pub(crate) groups: Vec<SquashRequest>,
    pub(crate) source: Oid,
    pub(crate) message: Option<&'a str>,
    pub(crate) request: Option<&'a str>,
}
