use crate::PushRefusal;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushOutcome {
    Pushed,
    UpToDate,
    Refused(PushRefusal),
}
