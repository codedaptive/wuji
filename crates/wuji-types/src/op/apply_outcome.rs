use crate::OpRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyOutcome {
    Repeated(OpRecord),
    Done(OpRecord),
    Failed(OpRecord),
}
