use crate::release::plan::ReleaseOutcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RoundEnd {
    Done,
    Stale(String),
    Stop(ReleaseOutcome),
}
