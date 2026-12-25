use wuji_types::Oid;

use super::{LineRead, LineRole, UnfinishedPlan};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineInput<'a> {
    pub roles: &'a [LineRole],
    pub read: &'a LineRead,
    pub given: Option<&'a [Oid]>,
    pub defaults: Option<&'a [Oid]>,
    pub plan: Option<&'a UnfinishedPlan>,
}
