use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotFullRefName;

impl fmt::Display for NotFullRefName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a full ref name")
    }
}

impl std::error::Error for NotFullRefName {}
