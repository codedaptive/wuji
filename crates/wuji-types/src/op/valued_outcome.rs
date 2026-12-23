use super::ApplyOutcome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValuedOutcome {
    pub outcome: ApplyOutcome,
    pub values: Vec<(String, String)>,
}
