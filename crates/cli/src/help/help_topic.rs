use super::{HelpEntry, HelpGroup};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelpTopic {
    Program,
    Operator,
    Landing,
    Verb(&'static HelpGroup, &'static HelpEntry),
    Unknown(String),
    TooMany,
}
