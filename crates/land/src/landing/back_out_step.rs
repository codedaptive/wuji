use crate::landing::LandingState;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum BackOutStep {
    Nothing,
    NoState,
    Revert { landed: Box<LandingState>, onto: Oid },
    Elsewhere { expected: Oid },
}
