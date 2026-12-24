use super::MarkedRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteIntentOutcome {
    Opened(MarkedRecord),
    AlreadyOpen(MarkedRecord),
    Repeated(MarkedRecord),
}
