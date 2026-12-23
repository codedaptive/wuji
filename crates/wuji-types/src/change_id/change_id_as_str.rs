use super::ChangeId;

impl ChangeId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
