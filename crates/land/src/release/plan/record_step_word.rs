use super::RecordStep;

impl RecordStep {
    pub(crate) fn word(self) -> &'static str {
        match self {
            RecordStep::Write => "write",
            RecordStep::End => "end",
        }
    }
}
