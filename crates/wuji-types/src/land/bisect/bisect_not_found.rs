#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BisectNotFound {
    FailedPasses,
    LastPassFails,
}
