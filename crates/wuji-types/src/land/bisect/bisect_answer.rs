use super::{BisectNotFound, Culprit};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BisectAnswer {
    Culprit(Culprit),
    NotFound(BisectNotFound),
}
