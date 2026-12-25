#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdSource {
    UnfinishedPlan { at: u64 },
    LineRecord,
    LocalCopy,
    NewInRun,
}
