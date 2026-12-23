use super::{ChangeId, ChangeIdError};

const FORM: &str = "a change ID is 32 letters k..z";

impl ChangeId {
    pub fn parse(text: &str) -> Result<ChangeId, ChangeIdError> {
        let malformed = |reason: String| ChangeIdError::Malformed {
            text: text.to_string(),
            reason,
        };
        if let Some(bad) = text.chars().find(|c| !('k'..='z').contains(c)) {
            return Err(malformed(format!("{bad:?} is not a letter k..z; {FORM}")));
        }
        let length = text.chars().count();
        if length != 32 {
            return Err(malformed(format!("it has {length} chars; {FORM}")));
        }
        Ok(ChangeId(text.to_string()))
    }
}
