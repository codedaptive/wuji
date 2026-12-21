use crate::Oid;

impl Oid {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
