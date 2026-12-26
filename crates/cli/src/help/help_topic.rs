use super::HelpEntry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelpTopic {
    Program,
    Operator,
    Landing,
    Verb(&'static HelpEntry),
    Unknown(String),
    TooMany,
}
