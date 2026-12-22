use crate::landing::LandingState;
use gitio::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BackOutStep {
    Nothing,
    NoState,
    Revert { landed: Box<LandingState>, onto: Oid },
    Elsewhere { expected: Oid },
}
