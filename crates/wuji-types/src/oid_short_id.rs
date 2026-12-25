use crate::Oid;

impl Oid {
    pub fn short_id(&self) -> &str {
        &self.0[..self.0.len().min(12)]
    }
}
