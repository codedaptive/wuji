use crate::PublishAnswer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishOutcome {
    pub answer: PublishAnswer,
    pub pushed: bool,
}
