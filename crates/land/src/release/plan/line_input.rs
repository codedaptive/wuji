use super::{LineRead, LineRole, PinnedRole, UnfinishedPlan};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineInput<'a> {
    pub roles: &'a [LineRole],
    pub read: &'a LineRead,
    pub given: Option<&'a [PinnedRole]>,
    pub defaults: Option<&'a [PinnedRole]>,
    pub plan: Option<&'a UnfinishedPlan>,
}
