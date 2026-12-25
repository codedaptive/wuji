use super::MarkedRecord;

impl MarkedRecord {
    pub fn is_remote_marked(&self) -> bool {
        self.remote.is_some()
    }
}
